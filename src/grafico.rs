//! Deterministic SVG chart of the demo (boarding slack per crossing).
use crate::nucleo::{analyze, demo_input};

pub fn chart_svg() -> String {
    let res = analyze(&demo_input()).unwrap();
    let vals: Vec<f64> = res.rows.iter().map(|r| r.slack_min).collect();
    let lo = vals.iter().cloned().fold(0.0, f64::min);
    let hi = vals.iter().cloned().fold(lo + 1.0, f64::max);
    let (base, top) = (400.0, 70.0);
    let zero_y = base - (0.0 - lo) / (hi - lo) * (base - top);
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 920 480\">\n");
    s.push_str("<rect width=\"920\" height=\"480\" fill=\"#0a1220\"/>\n");
    s.push_str("<text x=\"46\" y=\"44\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\" fill=\"#eef6ff\">ARA 1823 — Boarding slack per crossing (min)</text>\n");
    s.push_str(&format!("<line x1=\"46\" y1=\"{:.1}\" x2=\"880\" y2=\"{:.1}\" stroke=\"#ffffff\" stroke-opacity=\".35\"/>\n", zero_y, zero_y));
    for (i, r) in res.rows.iter().enumerate() {
        let x = 70 + i * 200;
        let y = base - (r.slack_min - lo) / (hi - lo) * (base - top);
        let (y0, y1) = (y.min(zero_y), y.max(zero_y));
        s.push_str(&format!("<rect x=\"{}\" y=\"{:.1}\" width=\"120\" height=\"{:.1}\" rx=\"10\" fill=\"#38bdf8\"/>\n", x, y0, (y1 - y0).max(3.0)));
        s.push_str(&format!("<text x=\"{}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"19\" font-weight=\"bold\" fill=\"#eef6ff\">{}</text>\n", x + 60, y0 - 10.0, r.slack_min as i64));
        s.push_str(&format!("<text x=\"{}\" y=\"430\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#b9d2ea\">{}</text>\n", x + 60, r.name));
    }
    s.push_str("</svg>\n");
    s
}
