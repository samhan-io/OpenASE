//! Community directories that publish game addresses in HTML. JoinGameServers
//! uses copy buttons for Far Cry and IL-2. CEServers uses cneagle:// links.
//! Only the status query uses Far Cry's offset or Codename Eagle's fixed port.

use std::collections::{HashMap, HashSet};
use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, ToSocketAddrs};
use std::time::{Duration, Instant};

use crate::catalog::Master;

pub(crate) fn master_list(master: &Master, timeout: Duration) -> io::Result<Vec<String>> {
    let start = Instant::now();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .into();
    let html = agent
        .get(master.endpoint())
        .call()
        .map_err(io::Error::other)?
        .body_mut()
        .with_config()
        .limit(2 * 1024 * 1024)
        .read_to_string()
        .map_err(io::Error::other)?;
    if matches!(master, Master::CodenameEagle { .. }) {
        // https://ceservers.net/ lists the game port, including nonstandard ones.
        let links = html
            .split("href=\"cneagle://")
            .skip(1)
            .filter_map(|s| s.split_once('"').map(|(value, _)| value));
        return addresses(links, None, 0);
    }
    if matches!(master, Master::Il2 { .. }) {
        addresses(copy_buttons(&html), Some(start + timeout), 0)
    } else {
        addresses(copy_buttons(&html), None, 123)
    }
}

/// Only read the server copy buttons, ignoring addresses in unrelated text.
fn copy_buttons(html: &str) -> impl Iterator<Item = &str> {
    html.split("<button ").skip(1).filter_map(|button| {
        let (tag, _) = button.split_once('>')?;
        if !tag.contains("server-row__btn-copy") {
            return None;
        }
        let (_, value) = tag.split_once(" data-copy=\"")?;
        Some(value.split_once('"')?.0)
    })
}

/// IL-2 listings include DNS names. Store the resolved IPv4 address so that
/// aliases collapse onto one entry and private addresses can be excluded.
fn resolve<'a>(
    value: &'a str,
    deadline: Option<Instant>,
    cache: &mut HashMap<&'a str, Option<Ipv4Addr>>,
) -> Option<SocketAddrV4> {
    if let Ok(addr) = value.parse() {
        return Some(addr);
    }
    let deadline = deadline?;
    let (host, port) = value.rsplit_once(':')?;
    if !host.contains('.') || !crate::masters::valid_host(host) {
        return None;
    }
    let port = port.parse::<u16>().ok().filter(|&p| p > 0)?;
    // Some hosts advertise multiple sessions. Resolve each name once per
    // request and stop starting new lookups when the list timeout expires.
    let ip = cache.entry(host).or_insert_with(|| {
        if Instant::now() >= deadline {
            return None;
        }
        (host, port)
            .to_socket_addrs()
            .ok()?
            .find_map(|addr| match addr {
                SocketAddr::V4(v4) => Some(*v4.ip()),
                _ => None,
            })
    });
    ip.map(|ip| SocketAddrV4::new(ip, port))
}

fn addresses<'a>(
    values: impl Iterator<Item = &'a str>,
    dns_deadline: Option<Instant>,
    offset: u16,
) -> io::Result<Vec<String>> {
    let mut cache = HashMap::new();
    let mut seen = HashSet::new();
    let mut addresses = Vec::new();
    for value in values {
        let Some(addr) = resolve(value, dns_deadline, &mut cache) else {
            continue;
        };
        let ip = addr.ip();
        if addr.port() == 0
            || addr.port().checked_add(offset).is_none()
            || ip.is_unspecified()
            || ip.is_private()
            || ip.is_loopback()
            || ip.is_link_local()
            || ip.is_multicast()
            || ip.is_broadcast()
        {
            continue;
        }
        if seen.insert(addr) {
            addresses.push(addr.to_string());
        }
    }
    if addresses.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "no valid game addresses in server directory",
        ));
    }
    Ok(addresses)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_unique_game_ports() {
        let button = r#"<button type="button" class="server-row__btn server-row__btn-copy" data-copy="192.0.2.1:49001" aria-label="Copy">"#;
        let html = format!("{button}{button}{}", button.replace("49001", "49002"));
        assert_eq!(
            addresses(copy_buttons(&html), None, 123).unwrap(),
            ["192.0.2.1:49001", "192.0.2.1:49002"]
        );
    }

    #[test]
    fn ignores_unrelated_and_invalid_targets() {
        let html = r#"<button data-copy="192.0.2.2:49001">
        <button class="server-row__btn-copy" data-copy="127.0.0.1:49001">
        <button class="server-row__btn-copy" data-copy="192.0.2.1:0">
        <button class="server-row__btn-copy" data-copy="192.0.2.1:65535">
        <button class="server-row__btn-copy" data-copy="host:49001">"#;
        assert_eq!(
            addresses(copy_buttons(html), None, 123).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn il2_reuses_a_host_across_ports_without_repeating_dns() {
        let mut cache = HashMap::from([("game.example", Some(Ipv4Addr::new(192, 0, 2, 1)))]);
        let past = Some(Instant::now());
        for (value, port) in [("game.example:21000", 21000), ("game.example:21001", 21001)] {
            assert_eq!(resolve(value, past, &mut cache).unwrap().port(), port);
        }
        assert!(resolve("other.example:21000", past, &mut cache).is_none());
        assert!(resolve("game.example:21000", None, &mut cache).is_none());
    }
}
