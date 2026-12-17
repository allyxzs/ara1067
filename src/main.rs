use ara1067::grafico::chart_svg;
use ara1067::json::parse_stations;
use ara1067::nucleo::{demo_stations, filter, summarize, summary_json, Station, Summary};
use ara1067::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let (title, stations, lines, zones, boardings, accessible, interchanges, busiest, coverage, per_day) =
        match lang {
            "pt" => (
                "ARA 1067 — Atlas de Transporte Público (demo, 2026-12-17)",
                "estações", "linhas", "zonas", "embarques diários", "acessíveis",
                "integrações", "mais movimentada", "cobertura", "/dia",
            ),
            "es" => (
                "ARA 1067 — Atlas de Transporte Público (demo, 2026-12-17)",
                "estaciones", "líneas", "zonas", "embarques diarios", "accesibles",
                "transbordos", "más concurrida", "cobertura", "/día",
            ),
            _ => (
                "ARA 1067 — Public Transport Atlas (demo, 2026-12-17)",
                "stations", "lines", "zones", "daily boardings", "accessible",
                "interchanges", "busiest", "coverage", "/day",
            ),
        };
    println!("{}", title);
    println!(
        "{} {} · {} {} · {} {} · {} {} · {:.2}% {} · {} {} · {} {} ({}{})",
        s.station_count, stations, s.line_count, lines, s.zone_count, zones,
        s.total_boardings, boardings, s.accessible_pct, accessible,
        s.interchange_count, interchanges, busiest, s.busiest, s.busiest_boardings, per_day
    );
    for z in &s.zones {
        println!(
            "- {:<8} {} {:>6.2} · {} {} · {} {} · {} {} · {:.2}% {}",
            z.zone, coverage, z.coverage, z.stations, stations, z.lines, lines,
            z.boardings, boardings, z.accessible_pct, accessible
        );
    }
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:10670").expect("bind 127.0.0.1:10670");
    println!("ARA 1067 Public Transport Atlas at http://127.0.0.1:10670");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1067\",\"porta\":10670}",
            );
        } else if first.starts_with("GET /api/demo") {
            let s = summarize(&demo_stations()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/atlas") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_stations(body).and_then(|r| summarize(&r)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1067::json::escape(&e)),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn opt<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].as_str())
}

fn filtered(args: &[String], stations: Vec<Station>) -> Vec<Station> {
    filter(
        &stations,
        opt(args, "--line"),
        opt(args, "--zone"),
        opt(args, "--search"),
    )
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = opt(&args, "--lang").unwrap_or("en");
    if !["en", "pt", "es"].contains(&lang) {
        eprintln!("--lang must be en, pt or es");
        std::process::exit(2);
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1067 1.0.0"),
        "demo" => {
            let stations = filtered(&args, demo_stations());
            match summarize(&stations) {
                Ok(s) => show(&s, lang),
                Err(e) => {
                    eprintln!("error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "atlas" => {
            let path = args
                .get(1)
                .expect("usage: ara1067 atlas exemplo/estacoes.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let stations = parse_stations(&raw).expect("parse stations");
            let stations = filtered(&args, stations);
            match summarize(&stations) {
                Ok(s) => show(&s, lang),
                Err(e) => {
                    eprintln!("error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_stations())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | atlas <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es] [--line X] [--zone Y] [--search q]");
            std::process::exit(2);
        }
    }
}
