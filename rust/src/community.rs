//! Public service snapshots. Directory metadata never becomes a UDP ping.
//! Sources: crymp.org/api/servers, api.crysiswarsmp.com/servers and
//! api.worldunited.gg/serverlist.json (checked 2026-12-17).
use crate::model::{Listed, Server};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::HashSet,
    io,
    net::SocketAddrV4,
    sync::Mutex,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Feed {
    Crymp,
    CrysisWars,
    NfsWorld,
    FarCry2,
}

struct Snapshot {
    fetched: Instant,
    url: String,
    rows: Vec<Listed>,
}

impl Feed {
    /// A favorites refresh can request several rows from the same directory.
    /// Share a single download within a short window, separately for each feed.
    pub(crate) fn list(self, url: &str, timeout: Duration) -> io::Result<Vec<Listed>> {
        static CACHE: [Mutex<Option<Snapshot>>; 4] = [const { Mutex::new(None) }; 4];
        let mut cache = CACHE[self as usize]
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(snapshot) = cache.as_ref()
            && snapshot.url == url
            && snapshot.fetched.elapsed() < Duration::from_secs(10)
        {
            return Ok(snapshot.rows.clone());
        }
        let rows = if self == Self::NfsWorld {
            crate::nfsworld::master_list(url, timeout)?
        } else {
            let agent: ureq::Agent = ureq::Agent::config_builder()
                .timeout_global(Some(timeout))
                .build()
                .into();
            let body = agent
                .get(url)
                .call()
                .map_err(io::Error::other)?
                .body_mut()
                .with_config()
                .limit(4 * 1024 * 1024)
                .read_to_string()
                .map_err(io::Error::other)?;
            self.parse(&body)?
        };
        *cache = Some(Snapshot {
            fetched: Instant::now(),
            url: url.into(),
            rows: rows.clone(),
        });
        Ok(rows)
    }

    fn parse(self, body: &str) -> io::Result<Vec<Listed>> {
        // Longweep indexes sessions by ID instead of returning an array.
        if self == Self::FarCry2 {
            return crate::farcry2::parse(body);
        }
        let rows: Vec<Value> = serde_json::from_str(body)?;
        let mut seen = HashSet::new();
        Ok(rows
            .into_iter()
            .filter_map(|row| self.server(&row))
            .filter_map(|server| {
                let address = server.address();
                seen.insert(address.clone()).then_some(Listed {
                    address,
                    preview: Some(server),
                })
            })
            .collect())
    }

    fn server(self, r: &Value) -> Option<Server> {
        let (id, addr, name, map, mode, count, max, password, version) = match self {
            Self::Crymp if r["available"] == 1 => (
                "crysis",
                SocketAddrV4::new(
                    r["public_ip"].as_str()?.parse().ok()?,
                    r["public_port"].as_u64()?.try_into().ok()?,
                ),
                &r["name"],
                &r["mapnm"],
                &r["rules"],
                r["numpl"].as_u64()?.try_into().ok()?,
                r["maxpl"].as_u64()?.try_into().ok()?,
                &r["pass"],
                r["ver"].as_u64()?.to_string(),
            ),
            Self::CrysisWars if r["Game"] == "crysiswars" => {
                let (n, m) = r["Players"].as_str()?.split_once('/')?;
                (
                    "crysiswars",
                    r["Host"].as_str()?.parse().ok()?,
                    &r["Name"],
                    &r["Map"],
                    &r["Mode"],
                    n.parse().ok()?,
                    m.parse().ok()?,
                    &r["Password"],
                    r["Version"].as_str()?.to_owned(),
                )
            }
            _ => return None,
        };
        let ip = addr.ip();
        let name = name.as_str()?.trim();
        if addr.port() == 0
            || name.is_empty()
            || ip.octets()[0] == 0
            || ip.octets()[0] >= 224
            || ip.is_private()
            || ip.is_loopback()
            || ip.is_link_local()
        {
            return None;
        }
        let mut s = Server::new(id, &ip.to_string(), addr.port());
        s.listed = true;
        s.name = name.to_owned();
        s.map = map.as_str().unwrap_or_default().into();
        s.game_type = mode.as_str().unwrap_or_default().into();
        s.num_players = count;
        s.max_players = Some(max);
        s.password = password == "1" || password == 1 || password == true;
        s.rules.insert("version".into(), version);
        Some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn public_endpoints_are_deduplicated_and_kept_separate() {
        let original = json!({"name":"Example","public_ip":"192.0.2.2","public_port":11511,"local_port":42,"mapnm":"Mesa","rules":"PowerStruggle","available":1,"pass":"1","ver":6156,"numpl":1,"maxpl":32});
        let mut unavailable = original.clone();
        unavailable["available"] = json!(0);
        unavailable["public_port"] = json!(11111);
        let wars = json!({"Game":"crysiswars","Name":"Example","Host":"192.0.2.1:64100","Players":"2/12","Password":"0","Map":"Island","Mode":"InstantAction","Version":"1.1"});
        let body = json!([null, original, original, unavailable, wars, wars]).to_string();
        for (feed, address, game, players, private) in [
            (Feed::Crymp, "192.0.2.2:11511", "crysis", 1, true),
            (Feed::CrysisWars, "192.0.2.1:64100", "crysiswars", 2, false),
        ] {
            let rows = feed.parse(&body).unwrap();
            assert_eq!(rows.len(), 1);
            let s = rows[0].preview.as_ref().unwrap();
            assert!(s.listed && !s.online && s.ping.is_none());
            assert_eq!(s.game, game);
            assert_eq!(s.address(), address);
            assert_eq!((s.num_players, s.password), (players, private));
        }
    }
}
