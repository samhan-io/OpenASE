//! Background icon loading and texture lifetime for the navigation and server rows.
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver};

use eframe::egui::{ColorImage, Context, TextureHandle, TextureId, TextureOptions};
use openase::{catalog, game_icons, settings::Settings};

#[derive(Default)]
pub(super) struct GameIcons {
    textures: HashMap<&'static str, TextureHandle>,
    pending: Option<Receiver<(&'static str, Option<ColorImage>)>>,
}

// Resolve the opt-in before queueing work, even for games with a configured
// executable whose local icon might turn out to be missing.
fn allow_external_icon(id: &str, settings: &Settings) -> bool {
    game_icons::project_url(id).is_some_and(|url| {
        if url.starts_with("https://lutris.net/") {
            settings.download_lutris_icons
        } else {
            settings.download_project_icons
        }
    })
}

impl GameIcons {
    /// Replacing the receiver discards stale results if options change mid-load.
    pub fn reload(&mut self, ctx: &Context, settings: &Settings) {
        let jobs: Vec<_> = catalog::games()
            .iter()
            .filter_map(|game| {
                let config = settings.games.get(&game.id);
                let program = config.map_or("", |s| s.program_location.as_str());
                let custom = config.map_or("", |s| s.custom_icon.as_str());
                let external = allow_external_icon(&game.id, settings);
                if program.is_empty()
                    && custom.is_empty()
                    && game_icons::artwork_app(game).is_none()
                    && !external
                {
                    self.textures.remove(game.id.as_str());
                    return None;
                }
                Some((game, program.to_owned(), custom.to_owned(), external))
            })
            .collect();
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        let ctx = ctx.clone();
        let download = settings.download_steam_icons;
        std::thread::spawn(move || {
            // Complete the local pass first, even when Steam is unreachable.
            let mut missing = Vec::new();
            for (game, program, custom, external) in jobs {
                let pixels = game_icons::load(game, &program, &custom).map(|rgba| {
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    ColorImage::from_rgba_unmultiplied(size, rgba.as_raw())
                });
                if pixels.is_none() {
                    let app = game_icons::artwork_app(game).filter(|_| download);
                    if app.is_some() || external {
                        missing.push((game.id.as_str(), app));
                    }
                }
                if tx.send((game.id.as_str(), pixels)).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
            if missing.is_empty() {
                return;
            }
            let downloader = game_icons::ArtworkDownloader::default();
            for (id, app) in missing {
                let pixels = match app {
                    Some(app) => downloader.load(app),
                    None => downloader.load_project(id),
                }
                .map(|rgba| {
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    ColorImage::from_rgba_unmultiplied(size, rgba.as_raw())
                });
                if tx.send((id, pixels)).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
    }

    pub fn poll(&mut self, ctx: &Context) {
        let Some(rx) = &self.pending else { return };
        while let Ok((id, pixels)) = rx.try_recv() {
            if let Some(image) = pixels {
                let texture = ctx.load_texture(format!("game-{id}"), image, TextureOptions::LINEAR);
                self.textures.insert(id, texture);
            } else {
                self.textures.remove(id);
            }
        }
    }

    pub fn get(&self, id: &str) -> Option<TextureId> {
        self.textures.get(id).map(TextureHandle::id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::{Nav, OpenAseApp, ServerKey};
    use eframe::egui::{self, Color32, Pos2, RawInput, Rect, Vec2};
    use openase::model::Server;

    #[test]
    fn lutris_and_game_projects_have_separate_permissions() {
        let mut settings: Settings =
            serde_json::from_str(r#"{"download_project_icons":true,"download_steam_icons":true}"#)
                .unwrap();
        assert!(!allow_external_icon("ut2003", &settings));
        assert!(allow_external_icon("xonotic", &settings));
        settings.download_project_icons = false;
        settings.download_lutris_icons = true;
        assert!(allow_external_icon("ut2003", &settings));
        assert!(!allow_external_icon("xonotic", &settings));
        assert!(!allow_external_icon("unknown", &settings));
    }

    #[test]
    fn tree_servers_and_favorites_share_a_square_texture() {
        let ctx = Context::default();
        let mut app = OpenAseApp::from_settings(Settings::default());
        let mut server = Server::new("q3", "127.0.0.1", 27960);
        server.online = true;
        server.name = "Local".into();
        app.settings.favorites.push(ServerKey::of(&server).to_ref());
        app.upsert(server);
        let texture = ctx.load_texture(
            "fixture",
            ColorImage::filled([64, 64], Color32::GREEN),
            TextureOptions::LINEAR,
        );
        let id = texture.id();
        app.game_icons.textures.insert("q3", texture);
        for (tree, nav) in [
            (true, Nav::Game("q3".into())),
            (false, Nav::Game("q3".into())),
            (false, Nav::Favorites),
        ] {
            app.nav = nav;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1200., 5000.))),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                if tree {
                    app.tree(ui);
                } else {
                    app.server_list(ui);
                }
            });
            output.textures_delta.clear();
            let mesh = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Mesh(mesh) if mesh.texture_id == id => Some(mesh),
                    _ => None,
                })
                .expect("game texture in row");
            assert_eq!(mesh.calc_bounds().size(), Vec2::splat(16.0));
        }
        let (tx, rx) = mpsc::channel();
        app.game_icons.pending = Some(rx);
        tx.send(("q3", None)).unwrap();
        app.game_icons.poll(&ctx);
        assert!(app.game_icons.get("q3").is_none());
    }
}
