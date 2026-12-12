//! Far Cry community discovery via https://joingameservers.com/far-cry-server.
//! The public HTML copy buttons contain game ports (observed 2026-12-12).
//! OpenASE adds the ASE offset only when querying a server.

use std::io;
use std::net::SocketAddrV4;
use std::time::Duration;

/// Far Cry prefixes colored text with a dollar sign and a single digit.
pub(crate) fn display_name(name: &str) -> String {
    let mut chars = name.chars().peekable();
    let mut text = String::new();
    while let Some(c) = chars.next() {
        if c != '$' || chars.next_if(char::is_ascii_digit).is_none() {
            text.push(c);
        }
    }
    text
}

pub(crate) fn master_list(url: &str, timeout: Duration) -> io::Result<Vec<String>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .into();
    let html = agent
        .get(url)
        .call()
        .map_err(io::Error::other)?
        .body_mut()
        .with_config()
        .limit(2 * 1024 * 1024)
        .read_to_string()
        .map_err(io::Error::other)?;
    parse_list(&html)
}

/// Only read the server copy buttons, ignoring addresses in unrelated text.
fn parse_list(html: &str) -> io::Result<Vec<String>> {
    let mut addresses = Vec::new();
    for button in html.split("<button ").skip(1) {
        let Some((tag, _)) = button.split_once('>') else {
            continue;
        };
        if !tag.contains("server-row__btn-copy") {
            continue;
        }
        let Some((value, _)) = tag
            .split_once(" data-copy=\"")
            .and_then(|(_, s)| s.split_once('"'))
        else {
            continue;
        };
        let Ok(addr) = value.parse::<SocketAddrV4>() else {
            continue;
        };
        let ip = addr.ip();
        if addr.port() == 0
            || addr.port().checked_add(123).is_none()
            || ip.is_unspecified()
            || ip.is_private()
            || ip.is_loopback()
            || ip.is_link_local()
            || ip.is_multicast()
            || ip.is_broadcast()
        {
            continue;
        }
        let address = addr.to_string();
        if !addresses.contains(&address) {
            addresses.push(address);
        }
    }
    if addresses.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "no Far Cry endpoints in JoinGameServers listing",
        ));
    }
    Ok(addresses)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_color_digits_only() {
        assert_eq!(
            display_name("$4FWL $8Official $31.33 $EU"),
            "FWL Official 1.33 $EU"
        );
    }

    #[test]
    fn keeps_unique_game_ports() {
        let button = r#"<button type="button" class="server-row__btn server-row__btn-copy" data-copy="192.0.2.1:49001" aria-label="Copy">"#;
        let html = format!("{button}{button}{}", button.replace("49001", "49002"));
        assert_eq!(
            parse_list(&html).unwrap(),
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
            parse_list(html).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
}
