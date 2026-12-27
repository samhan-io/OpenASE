//! A local snapshot stays separate from live servers, favorites and automatic refresh.
use super::{Msg, OpenAseApp};
use eframe::egui;
use egui_extras::{Column, TableBuilder};
use openase::{
    catalog,
    i18n::{fill, tr},
    snapshot::{self, Snapshot},
};
use std::collections::BTreeMap;

pub(crate) struct View {
    data: Snapshot,
    labels: BTreeMap<String, String>,
    selected: String,
    search: String,
    visible: Vec<usize>,
}

// Directory tags may describe multiple editions. Use a display label only;
// never choose a client or protocol from a snapshot.
fn label(tag: &str) -> String {
    let game = catalog::active_game(tag).or_else(|| {
        catalog::games().iter().find(|g| {
            g.directory_ids
                .iter()
                .any(|id| id.eq_ignore_ascii_case(tag))
        })
    });
    match game {
        Some(g) => format!("{} ({})", g.name, tag),
        None => tag.to_owned(),
    }
}

impl View {
    fn new(data: Snapshot) -> Self {
        let mut labels = BTreeMap::new();
        for row in &data.rows {
            labels
                .entry(row.gamename.clone())
                .or_insert_with(|| label(&row.gamename));
        }
        let visible = (0..data.rows.len()).collect();
        Self {
            data,
            labels,
            visible,
            selected: String::new(),
            search: String::new(),
        }
    }

    fn filter(&mut self) {
        let term = self.search.trim().to_lowercase();
        self.visible.clear();
        for (i, s) in self.data.rows.iter().enumerate() {
            if !self.selected.is_empty() && self.selected != s.gamename {
                continue;
            }
            if term.is_empty()
                || self.labels[&s.gamename].to_lowercase().contains(&term)
                || s.hostname.to_lowercase().contains(&term)
                || s.map.to_lowercase().contains(&term)
                || s.ip.to_string().contains(&term)
            {
                self.visible.push(i);
            }
        }
    }

    fn show(&mut self, ui: &mut egui::Ui) {
        let before = self.selected.clone();
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("snapshot-game")
                .selected_text(
                    self.labels
                        .get(&self.selected)
                        .map_or(tr("All identifiers"), String::as_str),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.selected, String::new(), tr("All identifiers"));
                    let mut entries: Vec<_> = self.labels.iter().collect();
                    entries.sort_by_cached_key(|(_, name)| name.to_lowercase());
                    for (id, name) in entries {
                        ui.selectable_value(&mut self.selected, id.clone(), name);
                    }
                });
            changed = ui
                .add(egui::TextEdit::singleline(&mut self.search).hint_text(tr("Filter servers")))
                .changed();
        });
        if changed || before != self.selected {
            self.filter();
        }
        ui.label(fill(
            tr("{} of {} servers · Recorded {} · Offline view"),
            &[
                &self.visible.len(),
                &self.data.rows.len(),
                &self.data.generated_at,
            ],
        ));
        let mut table = TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .auto_shrink(false)
            .column(Column::initial(142.0).clip(true))
            .column(Column::remainder().clip(true))
            .column(Column::initial(110.0).clip(true))
            .column(Column::initial(68.0))
            .column(Column::initial(164.0))
            .column(Column::initial(100.0));
        if changed || before != self.selected {
            table = table.scroll_to_row(0, None);
        }
        table
            .header(20.0, |mut h| {
                for title in [
                    tr("Game"),
                    tr("Server"),
                    tr("Map"),
                    tr("Players"),
                    tr("Address"),
                    tr("Query port"),
                ] {
                    h.col(|ui| {
                        ui.strong(title);
                    });
                }
            })
            .body(|body| {
                body.rows(20.0, self.visible.len(), |mut row| {
                    let s = &self.data.rows[self.visible[row.index()]];
                    row.col(|ui| {
                        ui.label(&self.labels[&s.gamename]);
                    });
                    row.col(|ui| {
                        ui.label(&s.hostname);
                    });
                    row.col(|ui| {
                        ui.label(&s.map);
                    });
                    row.col(|ui| {
                        if s.max_players == 0 {
                            ui.label(s.players.to_string());
                        } else {
                            ui.label(format!("{}/{}", s.players, s.max_players));
                        }
                    });
                    row.col(|ui| {
                        let address = format!("{}:{}", s.ip, s.game_port);
                        if ui
                            .link(&address)
                            .on_hover_text(tr("Copy address"))
                            .clicked()
                        {
                            ui.ctx().copy_text(address);
                        }
                    });
                    row.col(|ui| {
                        ui.label(s.query_port.to_string());
                    });
                })
            });
    }
}

impl OpenAseApp {
    pub(super) fn open_snapshot(&mut self, ctx: &egui::Context, tags: &[String]) {
        let Some(path) = rfd::FileDialog::new()
            .set_title(tr("Server snapshot"))
            .add_filter("JSON", &["json", "txt"])
            .pick_file()
        else {
            return;
        };
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        self.dialogs.snapshot_loading = true;
        let tags = tags.to_vec();
        std::thread::spawn(move || {
            let result = snapshot::read(&path)
                .map(|data| {
                    let mut view = View::new(data);
                    if let Some(tag) = view
                        .labels
                        .keys()
                        .find(|t| tags.iter().any(|id| t.eq_ignore_ascii_case(id)))
                    {
                        view.selected = tag.clone();
                        view.filter();
                    } else if let Some(tag) = tags.first() {
                        view.selected = tag.clone();
                        view.labels.insert(tag.clone(), label(tag));
                        view.filter();
                    }
                    view
                })
                .map_err(|e| e.to_string());
            let _ = tx.send(Msg::Snapshot(result));
            ctx.request_repaint();
        });
    }

    pub(super) fn snapshot_window(&mut self, ctx: &egui::Context) {
        let Some(view) = self.dialogs.snapshot.as_mut() else {
            return;
        };
        let mut open = true;
        egui::Window::new(tr("Server snapshot"))
            .default_size([900., 460.])
            .open(&mut open)
            .show(ctx, |ui| view.show(ui));
        if !open {
            self.dialogs.snapshot = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshot_keeps_unknown_tags_and_filters_locally() {
        let data=serde_json::from_str(r#"{"generatedAt":"2026-12-17","servers":[
        {"gamename":"xonotic","ip":"192.0.2.1","hostname":"EU","gamePort":26000,"queryPort":26000,"players":2,"maxPlayers":8,"map":"Darkzone"},
        {"gamename":"unknown-tag","ip":"192.0.2.2","hostname":"LAN","gamePort":1,"queryPort":2,"players":1,"maxPlayers":2,"map":"test"}]}"#).unwrap();
        let mut view = View::new(data);
        assert_eq!(view.labels["unknown-tag"], "unknown-tag");
        view.search = "darkZONE".into();
        view.filter();
        assert_eq!(view.visible, [0]);
        view.selected = "unknown-tag".into();
        view.filter();
        assert!(view.visible.is_empty());
        view.search.clear();
        view.filter();
        assert_eq!(view.visible, [1]);
    }
}
