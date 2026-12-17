use openase::nfsworld::parse_master_list;

#[test]
fn parses_public_launcher_entries_and_skips_development_and_malformed_rows() {
    let body = r#"[
        {"id":"wugg","name":"WorldUnited OFFICIAL","ip_address":"http://game.worldunited.gg:8080/Engine.svc","category":"SBRW"},
        {"id":"frss","name":"Freeroam Sparkserver","ip_address":"https://core.sparkserver.io/soapbox-race-core/Engine.svc/","category":"SBRW"},
        {"name":"Duplicate","ip_address":"https://core.sparkserver.io/soapbox-race-core/Engine.svc","category":"SBRW"},
        {"name":"Developer lab","ip_address":"https://core.thelab.nightriderz.world/Engine.svc","category":"DEV"},
        {"name":"Non-HTTP","ip_address":"file:///Engine.svc","category":"SBRW"},
        {"name":"Wrong path","ip_address":"https://core.sparkserver.io/index.html","category":"SBRW"},
        {"name":"Credentialed URL","ip_address":"https://user@core.sparkserver.io/Engine.svc","category":"SBRW"},
        {"name":"Query string","ip_address":"https://core.sparkserver.io/Engine.svc?q=1","category":"SBRW"},
        {"name":"Missing address","category":"SBRW"}
    ]"#;
    let listed = parse_master_list(body).unwrap();
    assert_eq!(listed.len(), 2);

    let worldunited = listed[0].preview.as_ref().unwrap();
    assert_eq!(listed[0].address, "game.worldunited.gg:8080");
    assert_eq!(worldunited.name, "WorldUnited OFFICIAL");
    assert_eq!(worldunited.game, "nfsworld");
    assert!(worldunited.listed);
    assert!(!worldunited.online);

    let sparkserver = listed[1].preview.as_ref().unwrap();
    assert_eq!(listed[1].address, "core.sparkserver.io:443");
    assert_eq!(
        sparkserver.rule("launcher_url"),
        Some("https://core.sparkserver.io/soapbox-race-core/Engine.svc")
    );
    assert!(sparkserver.max_players.is_none());
    assert!(sparkserver.rule("onlineNumber").is_none());
}

#[test]
fn rejects_invalid_directory_format() {
    assert!(parse_master_list(r#"{"servers": []}"#).is_err());
    assert!(parse_master_list("[]").unwrap().is_empty());
}
