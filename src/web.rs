pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1731 — Futsal Tactics Board</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#38bdf833,transparent),#06121c;color:#f4f7f5;min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(27px,5vw,45px);margin:4px 0;line-height:1.08}.sub{color:#9cc8de;max-width:650px;line-height:1.5}
.badge{color:#38bdf8;font-weight:800;letter-spacing:.18em}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);padding:5px;border-radius:999px;backdrop-filter:blur(10px);flex-wrap:wrap}
.langs button{border:0;background:transparent;color:#f4f7f5;padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#38bdf8;color:#101418}
.card{background:#0a2233d9;border:1px solid #38bdf855;border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.45);min-width:0}
.grid{display:grid;gap:18px;margin-top:20px;grid-template-columns:1.25fr 1fr}@media(max-width:840px){.grid{grid-template-columns:1fr}}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(128px,1fr));gap:12px}
.metric{background:rgba(255,255,255,.05);border-radius:18px;padding:16px;min-width:0}
.metric b{font-size:clamp(23px,4vw,35px);display:block;color:#38bdf8;overflow-wrap:anywhere}
.metric span,.fld span{color:#9cc8de;font-size:13px;line-height:1.35}
.fld{display:flex;flex-direction:column;gap:6px;flex:1 1 150px;min-width:0}
input{background:#06121c;border:1px solid #38bdf866;color:#f4f7f5;border-radius:12px;padding:12px;font-size:16px;width:100%}
form{display:flex;flex-wrap:wrap;gap:12px;align-items:end}
button.go{background:#38bdf8;color:#101418;border:0;border-radius:999px;padding:13px 26px;font-weight:800;cursor:pointer;flex:1 1 180px}
table{width:100%;border-collapse:collapse}td{padding:9px 6px;border-bottom:1px solid rgba(255,255,255,.08);overflow-wrap:anywhere}
td:last-child{text-align:right;font-weight:700}
.chips{display:flex;flex-wrap:wrap;gap:10px}
.chip{background:#38bdf81f;border:1px solid #38bdf866;border-radius:999px;padding:9px 15px;font-weight:600}
footer{color:#9cc8de;margin-top:22px;font-size:13px;line-height:1.5}
svg{width:100%;height:auto;display:block}
</style></head><body><div class="wrap">
<header><div><div class="badge">ARA 1731</div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2><div id="hero"></div>
<div class="metrics" id="metrics" style="margin-top:16px"></div></section>
<section class="card"><h2 data-i18n="calculate"></h2>
<form id="form"><label class="fld"><span data-i18n="in_system"></span><input id="f_system" type="number" step="any" min="1" max="3" value="1"></label><label class="fld"><span data-i18n="in_press"></span><input id="f_press" type="number" step="any" min="0" max="10" value="7"></label><label class="fld"><span data-i18n="in_width"></span><input id="f_width" type="number" step="any" min="0" max="10" value="8"></label><label class="fld"><span data-i18n="in_rotations"></span><input id="f_rotations" type="number" step="any" min="0" max="20" value="12"></label><label class="fld"><span data-i18n="in_fouls"></span><input id="f_fouls" type="number" step="any" min="0" max="5" value="2"></label><label class="fld"><span data-i18n="in_score_diff"></span><input id="f_score_diff" type="number" step="any" min="-5" max="5" value="1"></label><button class="go" type="submit" data-i18n="calculate"></button></form>
<h3 data-i18n="result"></h3><div id="rows"></div>
<p class="sub" data-i18n="note"></p></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="plan"></h2><div class="chips" id="chips"></div></section>
<footer data-i18n="footer"></footer></div>
<script>
const I18N = {"en": {"title": "Futsal Tactics Board", "subtitle": "Rotations, pressing and set pieces for the small court — local and private.", "hero": "Small court, live arrows", "calculate": "Draw the board", "result": "Board reading", "plan": "Set-piece menu", "note": "System: 1 = 3-1 with pivot, 2 = 4-0 rotating, 3 = 2-2. Scores are coaching heuristics, not a guarantee — watch the actual game.", "rec_high": "Press high and rotate — the board is tilted your way", "rec_mid": "Balanced board — sharpen the far-post run", "rec_low": "Drop the press, protect the middle, reset rotations", "rec_warn": "Foul trouble — ease off contact, the sixth foul gives a free shot", "score_label": "Board score /100", "recommendation": "Recommendation", "footer": "ARA 1731 · runs only on 127.0.0.1:17310 · no data leaves this machine", "in_system": "System (1=3-1, 2=4-0, 3=2-2)", "in_press": "Pressing intensity (0–10)", "in_width": "Court width used (0–10)", "in_rotations": "Rotations per minute", "in_fouls": "Team fouls this half (0–5)", "in_score_diff": "Score difference", "m_coverage": "Court coverage", "m_pressing": "Pressing load", "m_foul_risk": "Foul risk", "m_tempo": "Rotation tempo", "r_score": "Overall score /100", "r_recommendation": "Recommendation", "chip_pivot_wall": "Pivot wall pass", "chip_diagonal": "Diagonal run", "chip_far_post": "Far-post finish", "chip_press_trap": "Sideline press trap", "chip_fly_keeper": "Fly-keeper 5v4"}, "pt": {"title": "Quadro Tático de Futsal", "subtitle": "Rotações, pressão e jogadas ensaiadas para a quadra pequena — local e privado.", "hero": "Quadra pequena, setas vivas", "calculate": "Desenhar o quadro", "result": "Leitura do quadro", "plan": "Cardápio de jogadas ensaiadas", "note": "Sistema: 1 = 3-1 com pivô, 2 = 4-0 girando, 3 = 2-2. Os índices são heurísticas de treino, não garantia — observe o jogo real.", "rec_high": "Pressione alto e gire — o quadro está inclinado a seu favor", "rec_mid": "Quadro equilibrado — afie a corrida no segundo poste", "rec_low": "Baixe a pressão, proteja o meio e reinicie as rotações", "rec_warn": "Problema de faltas — alivie o contato, a sexta falta dá tiro livre", "score_label": "Índice do quadro /100", "recommendation": "Recomendação", "footer": "ARA 1731 · roda só em 127.0.0.1:17310 · nenhum dado sai desta máquina", "in_system": "Sistema (1=3-1, 2=4-0, 3=2-2)", "in_press": "Intensidade da pressão (0–10)", "in_width": "Largura da quadra usada (0–10)", "in_rotations": "Rotações por minuto", "in_fouls": "Faltas do time no tempo (0–5)", "in_score_diff": "Diferença no placar", "m_coverage": "Cobertura da quadra", "m_pressing": "Carga da pressão", "m_foul_risk": "Risco de faltas", "m_tempo": "Ritmo de rotação", "r_score": "Índice geral /100", "r_recommendation": "Recomendação", "chip_pivot_wall": "Parede no pivô", "chip_diagonal": "Corrida diagonal", "chip_far_post": "Finalização no segundo poste", "chip_press_trap": "Armadilha de pressão na lateral", "chip_fly_keeper": "Goleiro-linha 5×4"}, "es": {"title": "Tablero Táctico de Futsal", "subtitle": "Rotaciones, presión y jugadas ensayadas para la cancha pequeña — local y privado.", "hero": "Cancha pequeña, flechas vivas", "calculate": "Dibujar el tablero", "result": "Lectura del tablero", "plan": "Menú de jugadas ensayadas", "note": "Sistema: 1 = 3-1 con pívot, 2 = 4-0 rotando, 3 = 2-2. Los índices son heurísticas de entrenamiento, no una garantía — mira el partido real.", "rec_high": "Presiona alto y rota — el tablero se inclina a tu favor", "rec_mid": "Tablero equilibrado — afina la llegada al segundo palo", "rec_low": "Baja la presión, protege el centro y reinicia las rotaciones", "rec_warn": "Problema de faltas — suaviza el contacto, la sexta falta da tiro libre", "score_label": "Índice del tablero /100", "recommendation": "Recomendación", "footer": "ARA 1731 · corre solo en 127.0.0.1:17310 · ningún dato sale de esta máquina", "in_system": "Sistema (1=3-1, 2=4-0, 3=2-2)", "in_press": "Intensidad de presión (0–10)", "in_width": "Ancho de cancha usado (0–10)", "in_rotations": "Rotaciones por minuto", "in_fouls": "Faltas del equipo en el tiempo (0–5)", "in_score_diff": "Diferencia en el marcador", "m_coverage": "Cobertura de la cancha", "m_pressing": "Carga de presión", "m_foul_risk": "Riesgo de faltas", "m_tempo": "Ritmo de rotación", "r_score": "Índice general /100", "r_recommendation": "Recomendación", "chip_pivot_wall": "Pared con el pívot", "chip_diagonal": "Carrera diagonal", "chip_far_post": "Finalización al segundo palo", "chip_press_trap": "Trampa de presión en la banda", "chip_fly_keeper": "Portero-jugador 5×4"}};
const FIELDS = ["system", "press", "width", "rotations", "fouls", "score_diff"];
let lang = localStorage.getItem("ara1731-lang") || "en";
if (!I18N[lang]) lang = "en";
let last = null;
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function applyLang(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(el => el.textContent = t(el.dataset.i18n));
  document.querySelectorAll(".langs button").forEach(b => b.classList.toggle("on", b.dataset.lang === lang));
  if (last) render(last);
}
document.querySelectorAll(".langs button").forEach(b => b.onclick = () => {
  lang = b.dataset.lang; localStorage.setItem("ara1731-lang", lang); applyLang();
});
function heroSvg(d){ const A='#38bdf8';let s=`<svg viewBox="0 0 700 400" role="img"><rect x="30" y="40" width="640" height="320" rx="18" fill="rgba(56,189,248,.07)" stroke="${A}" stroke-width="3"/><line x1="350" y1="40" x2="350" y2="360" stroke="${A}" opacity=".5"/><circle cx="350" cy="200" r="58" fill="none" stroke="${A}" opacity=".6"/><path d="M30 110 A95 95 0 0 1 30 290" fill="none" stroke="${A}" opacity=".6"/><path d="M670 110 A95 95 0 0 0 670 290" fill="none" stroke="${A}" opacity=".6"/><rect x="18" y="165" width="12" height="70" fill="${A}"/><rect x="670" y="165" width="12" height="70" fill="${A}"/>`;
const pts=[[120,200],[250,95],[250,305],[430,140],[560,230]];
pts.forEach((p,i)=>{s+=`<circle cx="${p[0]}" cy="${p[1]}" r="24" fill="rgba(56,189,248,${.3+i*.12})" stroke="${A}" stroke-width="2"/><text x="${p[0]}" y="${p[1]+6}" fill="#eaf7ff" font-size="16" font-weight="800" text-anchor="middle">${i+1}</text>`;});
s+=`<defs><marker id="ah" markerWidth="8" markerHeight="8" refX="6" refY="3" orient="auto"><path d="M0 0 L7 3 L0 6 Z" fill="${A}"/></marker></defs>`;
[[250,95,400,120],[430,140,545,215],[250,305,420,265],[120,200,225,115]].forEach(a=>{s+=`<line x1="${a[0]}" y1="${a[1]}" x2="${a[2]}" y2="${a[3]}" stroke="${A}" stroke-width="3" stroke-dasharray="7 6" marker-end="url(#ah)"/>`;});
s+=`<text x="350" y="392" fill="${A}" font-size="20" font-weight="800" text-anchor="middle">${d.score.toFixed(0)} / 100</text></svg>`;return s; }
function render(d){
  last = d;
  document.getElementById("metrics").innerHTML = d.metrics.map(m =>
    `<div class="metric"><b>${m.v}</b><span>${t("m_"+m.k)}</span></div>`).join("");
  document.getElementById("rows").innerHTML = "<table>" + d.rows.map(r =>
    `<tr><td>${t("r_"+r.k)}</td><td>${String(r.v).startsWith("@")?t(String(r.v).slice(1)):r.v}</td></tr>`).join("") + "</table>";
  document.getElementById("chips").innerHTML = d.chips.map(c =>
    `<span class="chip">${t("chip_"+c)}</span>`).join("");
  document.getElementById("hero").innerHTML = heroSvg(d);
}
async function load(){ const r = await fetch("/api/demo"); render(await r.json()); }
document.getElementById("form").onsubmit = async e => {
  e.preventDefault();
  const body = {}; FIELDS.forEach(f => body[f] = parseFloat(document.getElementById("f_"+f).value));
  const r = await fetch("/api/board", {method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
  render(await r.json());
};
applyLang(); load();
</script></body></html>
"####;

use crate::nucleo::{analyze, demo_json, parse_input, report_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub fn health_json() -> String { "{\"ok\":true,\"agente\":\"ara1731\",\"porta\":17310}".to_string() }

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", health_json()),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("POST", "/api/board") => (200, "application/json", report_json(&analyze(parse_input(body)))),
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:17310")?;
    println!("ARA 1731 Futsal Tactics Board at http://127.0.0.1:17310");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 16384];
                let got = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..got]).to_string();
                let mut parts = req.split_whitespace();
                let method = parts.next().unwrap_or("GET").to_string();
                let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
                let (code, ctype, payload) = handle(&method, &path, &body);
                let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    code, ctype, payload.len(), payload);
                let _ = s.write_all(resp.as_bytes());
            });
        }
    }
    Ok(())
}
