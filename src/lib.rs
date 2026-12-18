//! ara1671 — Freshwater Ecology Lab: pond and river ecology sampling laboratory.
//! Local-first, no external crates. Demo data is fictional and fixed
//! (reference date 2026-12-18) so output is deterministic offline.
//! value = Samples; secondary = Dissolved O₂ (mg/L).

pub const PORT: u16 = 16710;
pub const PAGINA: &str = include_str!("pagina.html");

#[derive(Clone, Debug)]
pub struct Item {
    pub name: &'static str,
    pub value: f64,
    pub secondary: f64,
}

pub fn demo_items() -> Vec<Item> {
    vec![
    Item { name: "Headwater riffle", value: 12.0, secondary: 9.2 },
    Item { name: "Slow pool", value: 10.0, secondary: 7.8 },
    Item { name: "Pond margin", value: 14.0, secondary: 6.9 },
    Item { name: "Wetland inlet", value: 9.0, secondary: 5.8 },
    Item { name: "River bend", value: 11.0, secondary: 8.4 },
    Item { name: "Dam outflow", value: 8.0, secondary: 7.1 },
    ]
}

#[derive(Debug)]
pub struct Summary {
    pub count: usize,
    pub total: f64,
    pub average: f64,
    pub top: String,
    pub top_value: f64,
    pub top_share_pct: f64,
    pub secondary_average: f64,
}

fn r2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

pub fn analyze(items: &[Item]) -> Summary {
    if items.is_empty() {
        return Summary { count: 0, total: 0.0, average: 0.0, top: String::new(), top_value: 0.0, top_share_pct: 0.0, secondary_average: 0.0 };
    }
    let total: f64 = items.iter().map(|i| i.value).sum();
    let top = items.iter().max_by(|a, b| a.value.partial_cmp(&b.value).unwrap()).unwrap();
    Summary {
        count: items.len(),
        total: r2(total),
        average: r2(total / items.len() as f64),
        top: top.name.to_string(),
        top_value: top.value,
        top_share_pct: if total > 0.0 { (top.value / total * 1000.0).round() / 10.0 } else { 0.0 },
        secondary_average: r2(items.iter().map(|i| i.secondary).sum::<f64>() / items.len() as f64),
    }
}

/// Water quality index (simplified) (pts), from Dissolved O₂ (mg/L) (a) and Turbidity (NTU) (b).
pub fn helper(a: f64, b: f64) -> f64 { a * 9.0 + b * -0.4 + (20.0) }

pub fn level(v: f64) -> &'static str {
    if v < 50.0 { "low" } else if v < 80.0 { "moderate" } else { "high" }
}

fn num(v: f64) -> String {
    if v == v.trunc() { format!("{}", v as i64) } else { format!("{}", v) }
}

pub fn summary_json(s: &Summary) -> String {
    format!("{{\"agent\":\"ara1671\",\"count\":{},\"total\":{},\"average\":{},\"top\":\"{}\",\"top_value\":{},\"top_share_pct\":{},\"secondary_average\":{},\"reference_date\":\"2026-12-18\"}}",
        s.count, num(s.total), num(s.average), s.top, num(s.top_value), num(s.top_share_pct), num(s.secondary_average))
}

pub fn demo_json() -> String {
    let items = demo_items();
    let list: Vec<String> = items.iter().map(|i| format!("{{\"name\":\"{}\",\"value\":{},\"secondary\":{}}}", i.name, num(i.value), num(i.secondary))).collect();
    format!("{{\"agent\":\"ara1671\",\"name\":\"Freshwater Ecology Lab\",\"reference_date\":\"2026-12-18\",\"items\":[{}],\"summary\":{}}}",
        list.join(","), summary_json(&analyze(&items)))
}

/// Minimal parser for {"items":[{"name":..,"value":..,"secondary":..}]}.
pub fn parse_items(text: &str) -> Vec<(String, f64, f64)> {
    let mut out = Vec::new();
    for chunk in text.split("\"name\"").skip(1) {
        let name = chunk.split('"').nth(1).unwrap_or("").to_string();
        let grab = |key: &str| -> f64 {
            chunk.split(key).nth(1)
                .and_then(|r| r.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).find(|s| !s.is_empty() && *s != "-"))
                .and_then(|s| s.parse().ok()).unwrap_or(0.0)
        };
        out.push((name, grab("\"value\""), grab("\"secondary\"")));
    }
    out
}

pub fn grafico() -> String {
    let items = demo_items();
    let mx = items.iter().map(|i| i.value).fold(0.0f64, f64::max);
    let mut bars = String::new();
    for (i, it) in items.iter().enumerate() {
        let hgt = it.value / mx * 220.0;
        let x = 70 + i * 105;
        let name: String = it.name.chars().take(16).collect();
        bars += &format!("<rect x=\"{}\" y=\"{:.1}\" width=\"62\" height=\"{:.1}\" rx=\"8\" fill=\"#f87171\"/><text x=\"{}\" y=\"302\" fill=\"#dbe7ff\" font-size=\"12\" text-anchor=\"middle\">{}</text><text x=\"{}\" y=\"{:.1}\" fill=\"#fff\" font-size=\"14\" text-anchor=\"middle\">{}</text>",
            x, 280.0 - hgt, hgt, x + 31, name, x + 31, 268.0 - hgt, num(it.value));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"340\" viewBox=\"0 0 760 340\"><rect width=\"760\" height=\"340\" fill=\"#070a12\"/><text x=\"30\" y=\"38\" fill=\"#fff\" font-size=\"24\" font-family=\"sans-serif\">ara1671 — Freshwater Ecology Lab</text><text x=\"30\" y=\"62\" fill=\"#f87171\" font-size=\"15\" font-family=\"sans-serif\">Samples</text>{}</svg>\n", bars)
}
