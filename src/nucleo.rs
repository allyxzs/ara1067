//! Core of ARA 1067 Public Transport Atlas: stations, lines, zones and coverage.
//!
//! Coverage score per zone (0..100, documented and capped):
//! - stations: 7 points each, capped at 5 stations  -> up to 35
//! - distinct lines: 25/3 points each, capped at 3 -> up to 25
//! - accessible share: accessible_pct * 0.25       -> up to 25
//! - interchanges: 7.5 points each, capped at 2    -> up to 15

#[derive(Debug, Clone, PartialEq)]
pub struct Station {
    pub name: String,
    pub line: String,
    pub zone: String,
    pub x: f64, // schematic 0..100
    pub y: f64, // schematic 0..100
    pub daily_boardings: u64,
    pub accessible: bool,
    pub interchange: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ZoneSummary {
    pub zone: String,
    pub stations: usize,
    pub lines: usize,
    pub boardings: u64,
    pub accessible_pct: f64,
    pub interchanges: usize,
    pub coverage: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub station_count: usize,
    pub line_count: usize,
    pub zone_count: usize,
    pub total_boardings: u64,
    pub accessible_pct: f64,
    pub interchange_count: usize,
    pub busiest: String,
    pub busiest_boardings: u64,
    pub lines: Vec<String>,
    pub zones: Vec<ZoneSummary>, // ranked by coverage desc, then name
    pub stations: Vec<Station>,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Coverage score 0..100 for one zone (see module docs for the caps).
pub fn coverage_score(stations: usize, lines: usize, accessible_pct: f64, interchanges: usize) -> f64 {
    let s = stations.min(5) as f64 * 7.0;
    let l = lines.min(3) as f64 * (25.0 / 3.0);
    let a = accessible_pct.clamp(0.0, 100.0) * 0.25;
    let i = interchanges.min(2) as f64 * 7.5;
    round2(s + l + a + i)
}

pub fn validate(stations: &[Station]) -> Result<(), String> {
    if stations.is_empty() {
        return Err("no stations".into());
    }
    for (idx, s) in stations.iter().enumerate() {
        if s.name.trim().is_empty() {
            return Err("station without name".into());
        }
        if s.line.trim().is_empty() {
            return Err(format!("station {} without line", s.name));
        }
        if s.zone.trim().is_empty() {
            return Err(format!("station {} without zone", s.name));
        }
        if !(0.0..=100.0).contains(&s.x) || !(0.0..=100.0).contains(&s.y) {
            return Err(format!("schematic x/y out of 0..100 in {}", s.name));
        }
        for other in &stations[..idx] {
            if other.name == s.name && other.line == s.line {
                return Err(format!("duplicate station {} on line {}", s.name, s.line));
            }
        }
    }
    Ok(())
}

/// Filter by line and/or zone (exact) and/or free-text search (name/line/zone, case-insensitive).
pub fn filter<'a>(
    stations: &'a [Station],
    line: Option<&str>,
    zone: Option<&str>,
    query: Option<&str>,
) -> Vec<Station> {
    let q = query.map(|v| v.to_lowercase());
    stations
        .iter()
        .filter(|s| line.map_or(true, |l| s.line == l))
        .filter(|s| zone.map_or(true, |z| s.zone == z))
        .filter(|s| {
            q.as_ref().map_or(true, |q| {
                s.name.to_lowercase().contains(q)
                    || s.line.to_lowercase().contains(q)
                    || s.zone.to_lowercase().contains(q)
            })
        })
        .cloned()
        .collect()
}

fn distinct(values: impl Iterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for v in values {
        if !out.contains(&v) {
            out.push(v);
        }
    }
    out.sort();
    out
}

pub fn summarize(stations: &[Station]) -> Result<Summary, String> {
    validate(stations)?;
    let lines = distinct(stations.iter().map(|s| s.line.clone()));
    let zone_names = distinct(stations.iter().map(|s| s.zone.clone()));
    let total_boardings: u64 = stations.iter().map(|s| s.daily_boardings).sum();
    let accessible = stations.iter().filter(|s| s.accessible).count();
    let accessible_pct = round2(accessible as f64 / stations.len() as f64 * 100.0);
    let busiest = stations
        .iter()
        .max_by(|a, b| {
            a.daily_boardings
                .cmp(&b.daily_boardings)
                .then_with(|| b.name.cmp(&a.name))
        })
        .unwrap();

    let mut zones: Vec<ZoneSummary> = zone_names
        .iter()
        .map(|zone| {
            let in_zone: Vec<&Station> = stations.iter().filter(|s| &s.zone == zone).collect();
            let zone_lines = distinct(in_zone.iter().map(|s| s.line.clone())).len();
            let zone_accessible = in_zone.iter().filter(|s| s.accessible).count();
            let pct = round2(zone_accessible as f64 / in_zone.len() as f64 * 100.0);
            let interchanges = in_zone.iter().filter(|s| s.interchange).count();
            ZoneSummary {
                zone: zone.clone(),
                stations: in_zone.len(),
                lines: zone_lines,
                boardings: in_zone.iter().map(|s| s.daily_boardings).sum(),
                accessible_pct: pct,
                interchanges,
                coverage: coverage_score(in_zone.len(), zone_lines, pct, interchanges),
            }
        })
        .collect();
    zones.sort_by(|a, b| {
        b.coverage
            .partial_cmp(&a.coverage)
            .unwrap()
            .then_with(|| a.zone.cmp(&b.zone))
    });

    Ok(Summary {
        station_count: stations.len(),
        line_count: lines.len(),
        zone_count: zone_names.len(),
        total_boardings,
        accessible_pct,
        interchange_count: stations.iter().filter(|s| s.interchange).count(),
        busiest: busiest.name.clone(),
        busiest_boardings: busiest.daily_boardings,
        lines,
        zones,
        stations: stations.to_vec(),
    })
}

fn st(name: &str, line: &str, zone: &str, x: f64, y: f64, b: u64, acc: bool, inter: bool) -> Station {
    Station {
        name: name.into(),
        line: line.into(),
        zone: zone.into(),
        x,
        y,
        daily_boardings: b,
        accessible: acc,
        interchange: inter,
    }
}

/// Fictional deterministic demo network: 3 lines, 4 zones, 11 stations (2026-12-17).
pub fn demo_stations() -> Vec<Station> {
    vec![
        st("Hilltop", "Blue", "North", 38.0, 10.0, 7000, false, false),
        st("North Gate", "Blue", "North", 50.0, 18.0, 15000, true, false),
        st("Museum", "Blue", "Center", 42.0, 44.0, 18000, true, false),
        st("Central Hub", "Blue", "Center", 50.0, 50.0, 42000, true, true),
        st("Market", "Green", "Center", 56.0, 58.0, 26000, true, true),
        st("University", "Green", "East", 76.0, 62.0, 19000, true, false),
        st("Airport Link", "Green", "East", 92.0, 70.0, 12000, true, false),
        st("Harbor", "Green", "South", 48.0, 84.0, 21000, true, false),
        st("Old Town", "Red", "Center", 60.0, 40.0, 17000, false, false),
        st("Stadium", "Red", "East", 82.0, 38.0, 23000, true, true),
        st("South Park", "Red", "South", 64.0, 82.0, 9000, false, false),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let esc = crate::json::escape;
    let lines: Vec<String> = s.lines.iter().map(|l| format!("\"{}\"", esc(l))).collect();
    let zones: Vec<String> = s
        .zones
        .iter()
        .map(|z| {
            format!(
                "{{\"zone\":\"{}\",\"stations\":{},\"lines\":{},\"boardings\":{},\"accessible_pct\":{},\"interchanges\":{},\"coverage\":{}}}",
                esc(&z.zone), z.stations, z.lines, z.boardings, z.accessible_pct, z.interchanges, z.coverage
            )
        })
        .collect();
    let stations: Vec<String> = s
        .stations
        .iter()
        .map(|t| {
            format!(
                "{{\"name\":\"{}\",\"line\":\"{}\",\"zone\":\"{}\",\"x\":{},\"y\":{},\"daily_boardings\":{},\"accessible\":{},\"interchange\":{}}}",
                esc(&t.name), esc(&t.line), esc(&t.zone), t.x, t.y, t.daily_boardings, t.accessible, t.interchange
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1067\",\"date\":\"2026-12-17\",\"station_count\":{},\"line_count\":{},\"zone_count\":{},\"total_boardings\":{},\"accessible_pct\":{},\"interchange_count\":{},\"busiest\":\"{}\",\"busiest_boardings\":{},\"lines\":[{}],\"zones\":[{}],\"stations\":[{}]}}",
        s.station_count, s.line_count, s.zone_count, s.total_boardings, s.accessible_pct,
        s.interchange_count, esc(&s.busiest), s.busiest_boardings,
        lines.join(","), zones.join(","), stations.join(",")
    )
}
