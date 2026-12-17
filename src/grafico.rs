use crate::nucleo::{evaluate, LineShift};

/// OEE bars per line/shift with target-attainment marker, deterministic.
pub fn chart_svg(lines: &[LineShift]) -> String {
    let s = evaluate(lines).expect("demo lines are valid");
    let colors = |st: &str| match st {
        "world_class" => "#84cc16",
        "good" => "#f59e0b",
        "fair" => "#ea580c",
        _ => "#dc2626",
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 920 470\" role=\"img\" aria-label=\"OEE by line and shift\">\n");
    out.push_str("<rect width=\"920\" height=\"470\" fill=\"#1a0d04\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#fff7ed\">ARA 1227 — OEE by line/shift (bar) vs target attainment (|)</text>\n");
    for (i, p) in s.ranking.iter().enumerate() {
        let y = 88 + i * 68;
        let w = p.oee * 460.0;
        let mx = 300.0 + p.attainment.min(1.0) * 460.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#fed7aa\">{} · {}</text>",
            y + 23, p.line, p.shift
        ));
        out.push_str(&format!(
            "<rect x=\"300\" y=\"{}\" width=\"460\" height=\"34\" rx=\"9\" fill=\"#ffffff\" fill-opacity=\"0.12\"/>",
            y
        ));
        out.push_str(&format!(
            "<rect x=\"300\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"{}\"/>",
            y, w, colors(p.status)
        ));
        out.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{}\" width=\"4\" height=\"44\" fill=\"#fff7ed\"/>",
            mx, y - 5
        ));
        out.push_str(&format!(
            "<text x=\"776\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">OEE {:.1}%</text>\n",
            y + 23,
            p.oee * 100.0
        ));
    }
    out.push_str("</svg>\n");
    out
}
