use ara1067::grafico::chart_svg;
use ara1067::json::parse_stations;
use ara1067::nucleo::{coverage_score, demo_stations, filter, summarize, summary_json, Station};
use ara1067::web::PAGE;

#[test]
fn demo_summary() {
    let s = summarize(&demo_stations()).unwrap();
    assert_eq!(s.station_count, 11);
    assert_eq!(s.line_count, 3);
    assert_eq!(s.zone_count, 4);
    assert_eq!(s.total_boardings, 209000);
    assert_eq!(s.accessible_pct, 72.73);
    assert_eq!(s.interchange_count, 3);
    assert_eq!(s.busiest, "Central Hub");
    assert_eq!(s.busiest_boardings, 42000);
}

#[test]
fn zone_ranking_and_coverage() {
    let s = summarize(&demo_stations()).unwrap();
    let order: Vec<&str> = s.zones.iter().map(|z| z.zone.as_str()).collect();
    assert_eq!(order, vec!["Center", "East", "South", "North"]);
    let center = &s.zones[0];
    assert_eq!(center.stations, 4);
    assert_eq!(center.lines, 3);
    assert_eq!(center.boardings, 103000);
    assert_eq!(center.accessible_pct, 75.0);
    assert_eq!(center.coverage, 86.75);
    assert_eq!(s.zones[1].coverage, 70.17);
    assert_eq!(s.zones[3].coverage, 34.83);
}

#[test]
fn coverage_caps() {
    // Caps: 5 stations -> 35, 3 lines -> 25, 100% accessible -> 25, 2 interchanges -> 15.
    assert_eq!(coverage_score(9, 7, 100.0, 5), 100.0);
    assert_eq!(coverage_score(0, 0, 0.0, 0), 0.0);
    assert_eq!(coverage_score(1, 1, 50.0, 0), 27.83);
}

#[test]
fn filters() {
    let demo = demo_stations();
    assert_eq!(filter(&demo, Some("Blue"), None, None).len(), 4);
    assert_eq!(filter(&demo, None, Some("East"), None).len(), 3);
    assert_eq!(filter(&demo, Some("Green"), Some("East"), None).len(), 2);
    assert_eq!(filter(&demo, None, None, Some("harbor")).len(), 1);
    assert_eq!(filter(&demo, None, None, Some("CENTER")).len(), 4);
    assert!(filter(&demo, Some("Purple"), None, None).is_empty());
}

#[test]
fn errors() {
    assert!(summarize(&[]).is_err());
    let mut bad = demo_stations();
    bad[0].x = 101.0;
    assert!(summarize(&bad).is_err());
    let mut bad = demo_stations();
    bad[0].y = -1.0;
    assert!(summarize(&bad).is_err());
    let mut bad = demo_stations();
    bad[0].name = String::new();
    assert!(summarize(&bad).is_err());
    let mut bad = demo_stations();
    bad.push(bad[0].clone());
    assert!(summarize(&bad).is_err());
    assert!(parse_stations("{}").is_err());
    assert!(parse_stations(
        r#"{"stations":[{"name":"A","line":"Blue","zone":"Center","x":1,"y":2,"daily_boardings":-5,"accessible":true,"interchange":false}]}"#
    )
    .is_err());
}

#[test]
fn parse_example_matches_demo() {
    let raw = std::fs::read_to_string("exemplo/estacoes.json").unwrap();
    let stations = parse_stations(&raw).unwrap();
    assert_eq!(stations, demo_stations());
    let s = summarize(&stations).unwrap();
    let json = summary_json(&s);
    assert!(json.contains("\"busiest\":\"Central Hub\""));
    assert!(json.contains("\"total_boardings\":209000"));
    assert!(json.contains("\"accessible\":false"));
    // Bare array form also parses.
    let bare = r#"[{"name":"A","line":"Blue","zone":"Center","x":1,"y":2,"daily_boardings":10,"accessible":true,"interchange":false}]"#;
    assert_eq!(parse_stations(bare).unwrap().len(), 1);
    let one = parse_stations(
        r#"{"stations":[{"name":"A","line":"Blue","zone":"Center","x":1,"y":2,"daily_boardings":10,"accessible":true,"interchange":false}]}"#,
    )
    .unwrap();
    assert_eq!(one.len(), 1);
    assert!(one[0].accessible && !one[0].interchange);
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_stations()), chart_svg(&demo_stations()));
    let svg = chart_svg(&demo_stations());
    for needle in ["Center", "East", "86.75", "103000 boardings/day", "#3fd0ff"] {
        assert!(svg.contains(needle), "missing {needle}");
    }
}

#[test]
fn station_struct_roundtrip() {
    let s = Station {
        name: "X".into(),
        line: "Blue".into(),
        zone: "Center".into(),
        x: 0.0,
        y: 100.0,
        daily_boardings: 0,
        accessible: false,
        interchange: false,
    };
    assert_eq!(summarize(&[s]).unwrap().accessible_pct, 0.0);
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{",
        "pt:{",
        "es:{",
        "localStorage",
        "ara1067-lang",
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
        "#3fd0ff",
        "/api/atlas",
        "/api/demo",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in [
        "title", "subtitle", "map", "maphint", "detail", "ranking", "stationlist", "try",
        "tryhint", "analyze", "limits", "stations", "lines", "zones", "boardings",
        "accessible", "interchanges", "busiest", "coverage", "linename", "zonename", "yes", "no",
        "all", "searchph", "ok", "err",
    ] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in [
            "README.md",
            "README.pt-BR.md",
            "README.es.md",
            "assets/demo.gif",
            "assets/print.png",
            "assets/grafico.svg",
            "assets/logo.svg",
            "127.0.0.1:10670",
            "GTFS",
        ] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
