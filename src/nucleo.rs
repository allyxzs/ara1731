//! Futsal Tactics Board core: deterministic heuristics, standard library only.
pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 { v.max(lo).min(hi) }
pub fn absf(v: f64) -> f64 { v.abs() }
pub fn maxf(a: f64, b: f64) -> f64 { a.max(b) }
pub fn minf(a: f64, b: f64) -> f64 { a.min(b) }
#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub system: f64,
    pub press: f64,
    pub width: f64,
    pub rotations: f64,
    pub fouls: f64,
    pub score_diff: f64,
}
#[derive(Clone, Debug)]
pub struct Report {
    pub metrics: Vec<(&'static str, String, f64)>,
    pub score: f64,
    pub recommendation: &'static str,
    pub chips: Vec<&'static str>,
}
fn fmt(v: f64, dec: usize, suf: &str) -> String { format!("{:.dec$}{}", v, suf, dec = dec) }
pub fn analyze(inp: Input) -> Report {
    let system = clamp(inp.system, 1.0, 3.0);
    let press = clamp(inp.press, 0.0, 10.0);
    let width = clamp(inp.width, 0.0, 10.0);
    let rotations = clamp(inp.rotations, 0.0, 20.0);
    let fouls = clamp(inp.fouls, 0.0, 5.0);
    let score_diff = clamp(inp.score_diff, -5.0, 5.0);
    let coverage = clamp(width*7.0+rotations*1.5+(3.0-absf(system-2.0))*5.0,0.0,100.0);
    let pressing = clamp(press*9.0+rotations*0.8-fouls*4.0,0.0,100.0);
    let foul_risk = clamp(fouls*18.0+press*2.0,0.0,100.0);
    let tempo = clamp(rotations*4.0+press*2.0,0.0,100.0);
    let score = clamp(coverage*0.35+pressing*0.30+tempo*0.20+(100.0-foul_risk)*0.15+score_diff*1.5,0.0,100.0);
    let recommendation = if fouls >= 4.0 { "rec_warn" }
        else if score >= 72.0 { "rec_high" }
        else if score >= 50.0 { "rec_mid" } else { "rec_low" };
    Report { metrics: vec![("coverage", fmt(coverage, 0, ""), coverage), ("pressing", fmt(pressing, 0, ""), pressing), ("foul_risk", fmt(foul_risk, 0, "%"), foul_risk), ("tempo", fmt(tempo, 0, ""), tempo)], score, recommendation, chips: vec!["pivot_wall", "diagonal", "far_post", "press_trap", "fly_keeper"] }
}
pub fn demo_input() -> Input { Input { system: 1.0, press: 7.0, width: 8.0, rotations: 12.0, fouls: 2.0, score_diff: 1.0 } }
fn num_after(text: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = text.find(&pat)? + pat.len();
    let rest = &text[i..];
    let colon = rest.find(':')?;
    let t = rest[colon + 1..].trim_start();
    let end = t.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(t.len());
    t[..end].parse::<f64>().ok()
}
pub fn parse_input(text: &str) -> Input {
    let d = demo_input();
    Input { system: num_after(text, "system").unwrap_or(d.system), press: num_after(text, "press").unwrap_or(d.press), width: num_after(text, "width").unwrap_or(d.width), rotations: num_after(text, "rotations").unwrap_or(d.rotations), fouls: num_after(text, "fouls").unwrap_or(d.fouls), score_diff: num_after(text, "score_diff").unwrap_or(d.score_diff) }
}
pub fn rec_text(lang: &str, key: &str) -> &'static str {
    match (lang, key) {
        ("en", "rec_high") => "Press high and rotate — the board is tilted your way",
        ("en", "rec_mid") => "Balanced board — sharpen the far-post run",
        ("en", "rec_low") => "Drop the press, protect the middle, reset rotations",
        ("en", "rec_warn") => "Foul trouble — ease off contact, the sixth foul gives a free shot",
        ("pt", "rec_high") => "Pressione alto e gire — o quadro está inclinado a seu favor",
        ("pt", "rec_mid") => "Quadro equilibrado — afie a corrida no segundo poste",
        ("pt", "rec_low") => "Baixe a pressão, proteja o meio e reinicie as rotações",
        ("pt", "rec_warn") => "Problema de faltas — alivie o contato, a sexta falta dá tiro livre",
        ("es", "rec_high") => "Presiona alto y rota — el tablero se inclina a tu favor",
        ("es", "rec_mid") => "Tablero equilibrado — afina la llegada al segundo palo",
        ("es", "rec_low") => "Baja la presión, protege el centro y reinicia las rotaciones",
        ("es", "rec_warn") => "Problema de faltas — suaviza el contacto, la sexta falta da tiro libre",
        _ => "",
    }
}
pub fn title_text(lang: &str) -> &'static str {
    match lang {
        "en" => "Futsal Tactics Board",
        "pt" => "Quadro Tático de Futsal",
        "es" => "Tablero Táctico de Futsal",
        _ => "Futsal Tactics Board",
    }
}
pub fn metric_label(lang: &str, key: &str) -> &'static str {
    match (lang, key) {
        ("en", "coverage") => "Court coverage",
        ("en", "pressing") => "Pressing load",
        ("en", "foul_risk") => "Foul risk",
        ("en", "tempo") => "Rotation tempo",
        ("pt", "coverage") => "Cobertura da quadra",
        ("pt", "pressing") => "Carga da pressão",
        ("pt", "foul_risk") => "Risco de faltas",
        ("pt", "tempo") => "Ritmo de rotação",
        ("es", "coverage") => "Cobertura de la cancha",
        ("es", "pressing") => "Carga de presión",
        ("es", "foul_risk") => "Riesgo de faltas",
        ("es", "tempo") => "Ritmo de rotación",
        _ => "",
    }
}

pub fn report_json(r: &Report) -> String {
    let metrics: Vec<String> = r.metrics.iter()
        .map(|(k, v, raw)| format!("{{\"k\":\"{}\",\"v\":\"{}\",\"raw\":{:.4}}}", k, v, raw)).collect();
    let values: Vec<String> = r.metrics.iter().map(|(_, _, raw)| format!("{:.2}", raw)).collect();
    let labels: Vec<String> = r.metrics.iter().map(|(k, _, _)| format!("\"{}\"", k)).collect();
    let chips: Vec<String> = r.chips.iter().map(|c| format!("\"{}\"", c)).collect();
    format!("{{\"metrics\":[{}],\"rows\":[{{\"k\":\"score\",\"v\":\"{:.1}\"}},{{\"k\":\"recommendation\",\"v\":\"@{}\"}}],\"chips\":[{}],\"hero\":{{\"values\":[{}],\"labels\":[{}]}},\"score\":{:.4}}}",
        metrics.join(","), r.score, r.recommendation, chips.join(","), values.join(","), labels.join(","), r.score)
}
pub fn demo_json() -> String { report_json(&analyze(demo_input())) }
