use crate::nucleo::{summarize, Station};

/// Coverage (cyan bar, 0..100) and daily boardings (thin bar, scaled to the
/// busiest zone) per zone, ranked by coverage. Deterministic byte-for-byte.
pub fn chart_svg(stations: &[Station]) -> String {
    let s = summarize(stations).expect("demo stations are valid");
    let max_boardings = s.zones.iter().map(|z| z.boardings).max().unwrap_or(1) as f64;
    let height = 120 + s.zones.len() * 84;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Coverage and boardings by zone\">\n",
        height
    ));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#04121c\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#e8f8ff\">ARA 1067 — Coverage and boardings by zone</text>\n",
        height
    ));
    out.push_str("<text x=\"40\" y=\"74\" font-family=\"monospace\" font-size=\"14\" fill=\"#8fd8f2\">cyan = coverage score 0-100 · thin bar = daily boardings (scaled)</text>\n");
    for (i, z) in s.zones.iter().enumerate() {
        let y = 100 + i * 84;
        let w = z.coverage / 100.0 * 470.0;
        let bw = z.boardings as f64 / max_boardings * 470.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"17\" fill=\"#c9efff\">{}</text>",
            y + 24,
            crate::json::escape(&z.zone)
        ));
        out.push_str(&format!(
            "<rect x=\"220\" y=\"{}\" width=\"470\" height=\"30\" rx=\"9\" fill=\"#0d2a3a\"/><rect x=\"220\" y=\"{}\" width=\"{:.1}\" height=\"30\" rx=\"9\" fill=\"#3fd0ff\"/>",
            y, y, w
        ));
        out.push_str(&format!(
            "<rect x=\"220\" y=\"{}\" width=\"{:.1}\" height=\"10\" rx=\"5\" fill=\"#7ef0c1\"/>",
            y + 38,
            bw
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.2} · {} boardings/day</text>\n",
            232.0 + w,
            y + 22,
            z.coverage,
            z.boardings
        ));
    }
    out.push_str("</svg>\n");
    out
}
