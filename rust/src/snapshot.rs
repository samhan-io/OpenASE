//! Read local JSON snapshots of game server listings.

use std::fs::File;
use std::io::{self, Read};
use std::net::Ipv4Addr;
use std::path::Path;

use serde::{Deserialize, Deserializer, de::IgnoredAny};

const MAX_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Deserialize)]
pub struct Snapshot {
    #[serde(rename = "generatedAt")]
    pub generated_at: String,
    #[serde(rename = "servers", deserialize_with = "read_rows")]
    pub rows: Vec<Row>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub gamename: String,
    pub hostname: String,
    pub map: String,
    pub players: usize,
    #[serde(deserialize_with = "read_capacity")]
    pub max_players: usize,
    pub ip: Ipv4Addr,
    pub game_port: u16,
    pub query_port: u16,
}

/// Read a snapshot from disk. Skip malformed entries in a well-formed file.
pub fn read(path: &Path) -> io::Result<Snapshot> {
    read_bounded(File::open(path)?, MAX_BYTES)
}

fn read_bounded(input: impl Read, max_bytes: u64) -> io::Result<Snapshot> {
    let mut bytes = Vec::new();
    input.take(max_bytes + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Server snapshot exceeds the size limit",
        ));
    }
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    serde_json::from_slice(bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn read_capacity<'de, D: Deserializer<'de>>(deserializer: D) -> Result<usize, D::Error> {
    // Some listings use negative capacity values when capacity is unknown.
    let capacity = i64::deserialize(deserializer)?;
    usize::try_from(capacity.max(0)).map_err(serde::de::Error::custom)
}

fn read_rows<'de, D>(deserializer: D) -> Result<Vec<Row>, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::{SeqAccess, Visitor};
    use std::fmt;

    // Each array element is buffered separately so a bad row cannot abort
    // deserialization of the rest of the snapshot.
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Entry {
        Server(Row),
        Invalid(IgnoredAny),
    }

    struct Rows;

    impl<'de> Visitor<'de> for Rows {
        type Value = Vec<Row>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("an array of server rows")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut entries: A) -> Result<Vec<Row>, A::Error> {
            let mut rows = Vec::new();
            while let Some(entry) = entries.next_element::<Entry>()? {
                if let Entry::Server(row) = entry
                    && !row.gamename.trim().is_empty()
                    && row.game_port != 0
                    && row.query_port != 0
                {
                    rows.push(row);
                }
            }
            Ok(rows)
        }
    }

    deserializer.deserialize_seq(Rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_listings_and_skips_malformed_rows() {
        let valid = json!({
            "gamename": "ut2",
            "hostname": "Local server",
            "map": "DM-Asbestos",
            "players": 2,
            "maxPlayers": 16,
            "ip": "192.0.2.1",
            "gamePort": 7777,
            "queryPort": 7787,
            "verified": true,
            "roster": [{"name": "Ignored"}],
            "cvars": {"password": "Ignored"}
        });
        let mut bad_port = valid.clone();
        bad_port["gamePort"] = json!(0);
        let mut bad_ip = valid.clone();
        bad_ip["ip"] = json!("::1");
        let mut bad_capacity = valid.clone();
        bad_capacity["maxPlayers"] = json!("n/a");
        let mut unknown_capacity = valid.clone();
        unknown_capacity["maxPlayers"] = json!(-32);
        let file = tempfile::NamedTempFile::new().unwrap();
        let snapshot = json!({
            "generatedAt": "2026-12-17T13:04:40Z",
            "totalServers": 99,
            "servers": [bad_port, null, {}, bad_ip, bad_capacity, valid, unknown_capacity]
        });
        std::fs::write(file.path(), snapshot.to_string()).unwrap();

        let snapshot = read(file.path()).unwrap();
        assert_eq!(snapshot.generated_at, "2026-12-17T13:04:40Z");
        assert_eq!(snapshot.rows.len(), 2);
        let row = &snapshot.rows[0];
        assert_eq!(row.gamename, "ut2");
        assert_eq!(row.hostname, "Local server");
        assert_eq!(row.map, "DM-Asbestos");
        assert_eq!((row.players, row.max_players), (2, 16));
        assert_eq!(row.ip, Ipv4Addr::new(192, 0, 2, 1));
        assert_eq!((row.game_port, row.query_port), (7777, 7787));
        assert_eq!(snapshot.rows[1].max_players, 0);
    }

    #[test]
    fn enforces_the_byte_limit_and_requires_the_snapshot_shape() {
        let bytes = br#"{"generatedAt":"","servers":[]}"#;
        assert!(read_bounded(&bytes[..], bytes.len() as u64).is_ok());
        assert_eq!(
            read_bounded(&bytes[..], bytes.len() as u64 - 1)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        for invalid in ["{}", r#"{"generatedAt":"","servers":{}}"#, "{"] {
            assert_eq!(
                read_bounded(invalid.as_bytes(), MAX_BYTES)
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::InvalidData
            );
        }
    }
}
