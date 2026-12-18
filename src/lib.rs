//! ARA 1795 Ultimate Frisbee Playbook — ultimate frisbee cuts, stacks and throws playbook. Standard library only.
pub const PORT: u16 = 17950;
pub const ACCENT: &str = "#34d399";
pub const FIELDS: &[(&str, f64, bool, f64)] = &[("success",1.0,false,0.45),("distance_m",40.0,false,0.25),("wind_kmh",30.0,true,0.2),("difficulty",10.0,true,0.1)];
pub const VERDICTS: &[(&str, &str, &str)] = &[("Call it with confidence","Chame com confiança","Llámala con confianza"),("Solid option","Opção sólida","Opción sólida"),("High risk today","Risco alto hoje","Riesgo alto hoy")];
#[derive(Clone, Debug)]
pub struct Item { pub name: String, pub vals: Vec<f64> }
#[derive(Clone, Debug)]
pub struct Row { pub name: String, pub score: f64, pub verdict: String }
#[derive(Clone, Debug)]
pub struct Summary { pub count: usize, pub average: f64, pub best: String, pub rows: Vec<Row>, pub totals: Vec<f64> }
pub fn score(vals: &[f64]) -> f64 {
    let mut s = 0.0;
    for (i, (_, mx, inv, w)) in FIELDS.iter().enumerate() {
        let v = (vals.get(i).copied().unwrap_or(0.0).clamp(0.0, *mx)) / mx;
        s += w * if *inv { 1.0 - v } else { v };
    }
    (s * 10000.0).round() / 100.0
}
pub fn verdict(score: f64, lang: &str) -> &'static str {
    let v = if score >= 70.0 { &VERDICTS[0] } else if score >= 45.0 { &VERDICTS[1] } else { &VERDICTS[2] };
    match lang { "pt" => v.1, "es" => v.2, _ => v.0 }
}
pub fn summarize(items: &[Item]) -> Result<Summary, String> {
    if items.is_empty() { return Err("items must not be empty".into()); }
    let mut rows = Vec::new(); let mut totals = vec![0.0; FIELDS.len()];
    for it in items {
        if it.name.trim().is_empty() { return Err("item name must not be empty".into()); }
        if it.vals.len() != FIELDS.len() || it.vals.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return Err(format!("item {} needs non-negative numeric fields", it.name));
        }
        for (i, v) in it.vals.iter().enumerate() { totals[i] += v; }
        let sc = score(&it.vals);
        rows.push(Row { name: it.name.clone(), score: sc, verdict: verdict(sc, "en").into() });
    }
    rows.sort_by(|x, y| y.score.partial_cmp(&x.score).unwrap());
    let average = ((rows.iter().map(|r| r.score).sum::<f64>() / rows.len() as f64) * 100.0).round() / 100.0;
    Ok(Summary { count: rows.len(), average, best: rows[0].name.clone(), rows,
        totals: totals.iter().map(|t| (t * 100.0).round() / 100.0).collect() })
}
pub fn demo_items() -> Vec<Item> { vec![Item{name:"Vertical stack strike".into(),vals:vec![0.82,18.0,10.0,4.0]},Item{name:"Horizontal flow reset".into(),vals:vec![0.9,9.0,12.0,3.0]},Item{name:"Huck to the end zone".into(),vals:vec![0.48,38.0,14.0,8.0]},Item{name:"Break-side flick".into(),vals:vec![0.66,14.0,16.0,6.0]}] }
fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
pub fn summary_json(s: &Summary) -> String {
    let rows: Vec<String> = s.rows.iter().map(|r| format!(
        "{{\"name\":\"{}\",\"score\":{:.2},\"verdict\":\"{}\"}}", esc(&r.name), r.score, esc(&r.verdict))).collect();
    let totals: Vec<String> = FIELDS.iter().zip(&s.totals).map(|(f, t)| format!("\"{}\":{:.2}", f.0, t)).collect();
    format!("{{\"count\":{},\"average\":{:.2},\"best\":\"{}\",\"items\":[{}],\"totals\":{{{}}}}}",
        s.count, s.average, esc(&s.best), rows.join(","), totals.join(","))
}
/// Minimal JSON reader for {"items":[{"name":..,"field":number}]}.
pub fn parse_items(text: &str) -> Result<Vec<Item>, String> {
    let bytes = text.as_bytes(); let mut items = Vec::new(); let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            // find matching close (objects here are flat)
            let mut depth = 0; let mut j = i; let mut in_str = false; let mut esc_c = false;
            while j < bytes.len() {
                let c = bytes[j] as char;
                if in_str { if esc_c { esc_c = false; } else if c == '\\' { esc_c = true; } else if c == '"' { in_str = false; } }
                else if c == '"' { in_str = true; } else if c == '{' { depth += 1; }
                else if c == '}' { depth -= 1; if depth == 0 { break; } }
                j += 1;
            }
            let obj = &text[i..=j.min(text.len() - 1)];
            if obj.contains("\"items\"") { i += 1; continue; }
            if let Some(name) = json_string(obj, "name") {
                let mut vals = Vec::new();
                for (k, _, _, _) in FIELDS {
                    vals.push(json_number(obj, k).ok_or_else(|| format!("missing numeric field {}", k))?);
                }
                items.push(Item { name, vals });
            }
            i = j + 1;
        } else { i += 1; }
    }
    if items.is_empty() { return Err("no items found in JSON".into()); }
    Ok(items)
}
fn json_string(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key); let start = obj.find(&pat)? + pat.len();
    let rest = &obj[start..]; let q = rest.find('"')?; let rest = &rest[q + 1..];
    let mut out = String::new(); let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        if c == '\\' { out.push(chars.next()?); } else if c == '"' { return Some(out); } else { out.push(c); }
    }
    None
}
fn json_number(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key); let start = obj.find(&pat)? + pat.len();
    let rest = obj[start..].trim_start_matches(|c| c == ':' || c == ' ' || c == '\t' || c == '\n' || c == '\r');
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}
pub fn chart_svg() -> String {
    let s = summarize(&demo_items()).unwrap();
    let h = 90 + s.rows.len() * 56; let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"{}\" viewBox=\"0 0 640 {}\"><rect width=\"640\" height=\"{}\" fill=\"#0b1020\"/><text x=\"24\" y=\"40\" fill=\"#ffffff\" font-size=\"22\" font-weight=\"800\">ARA 1795 — Ultimate Frisbee Playbook</text>\n", h, h, h);
    for (i, r) in s.rows.iter().enumerate() {
        let y = 70 + i * 56; let w = (r.score * 5.2) as i64;
        out += &format!("<text x=\"24\" y=\"{}\" fill=\"#e5e7eb\" font-size=\"16\">{}</text><rect x=\"24\" y=\"{}\" width=\"520\" height=\"16\" rx=\"8\" fill=\"#ffffff22\"/><rect x=\"24\" y=\"{}\" width=\"{}\" height=\"16\" rx=\"8\" fill=\"{}\"/><text x=\"556\" y=\"{}\" fill=\"{}\" font-size=\"17\" font-weight=\"700\">{:.2}</text>\n",
            y + 18, r.name, y + 26, y + 26, w, ACCENT, y + 40, ACCENT, r.score);
    }
    out + "</svg>\n"
}
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1795 — Ultimate Frisbee Playbook</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(1000px 500px at 80% -10%,#34d39933,transparent),#0b1020;color:#e5e7eb}
.wrap{max-width:1080px;margin:0 auto;padding:24px 16px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
h1{font-size:clamp(26px,4vw,42px);margin:4px 0}.slogan{color:#34d399;font-size:18px;margin:2px 0}
.sub{color:#94a3b8}.pill{background:#ffffff14;border:1px solid #ffffff2a;border-radius:999px;padding:6px 14px;color:#cbd5e1}
.langs button{background:#ffffff10;color:#e5e7eb;border:1px solid #ffffff2e;border-radius:999px;padding:7px 16px;cursor:pointer;font-weight:700}
.langs button.on{background:#34d399;color:#0b1020;border-color:#34d399}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:18px;margin-top:20px}
.card{background:linear-gradient(160deg,#ffffff14,#ffffff07);border:1px solid #ffffff22;border-radius:22px;padding:20px;backdrop-filter:blur(8px)}
.big{font-size:52px;font-weight:800;color:#34d399;line-height:1}
textarea{width:100%;min-height:210px;background:#0f172acc;color:#e5e7eb;border:1px solid #ffffff2a;border-radius:14px;padding:12px;font-family:ui-monospace,monospace}
.btn{background:#34d399;color:#0b1020;border:0;border-radius:999px;padding:11px 22px;font-weight:800;cursor:pointer;margin:10px 8px 0 0}
.btn.ghost{background:#ffffff12;color:#e5e7eb;border:1px solid #ffffff2e}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:10px 0;border-bottom:1px solid #ffffff14}
.bar{height:9px;background:#ffffff18;border-radius:99px;overflow:hidden}.bar i{display:block;height:100%;background:linear-gradient(90deg,#34d399,#ffffff88)}
footer{color:#94a3b8;margin-top:26px}svg{width:100%;height:auto}
</style></head><body><div class="wrap">
<header><div><span class="pill">ARA 1795 · frisbee flight arc</span><h1 data-i="title"></h1>
<p class="slogan" data-i="slogan"></p><p class="sub" data-i="sub"></p></div>
<nav class="langs"><button data-lang="en">EN</button> <button data-lang="pt">PT</button> <button data-lang="es">ES</button></nav></header>
<section class="card"><h2 data-i="hero"></h2><svg viewBox="0 0 640 360" role="img"><path d="M60 280 Q320 20 580 240" fill="none" stroke="#34d399" stroke-width="5" stroke-dasharray="12 9"/><ellipse cx="470" cy="128" rx="58" ry="15" fill="#34d399" transform="rotate(18 470 128)"/><circle cx="60" cy="280" r="13" fill="#e5e7eb"/><path d="M60 300 L580 300" stroke="#475569" stroke-width="3"/><text x="320" y="345" fill="#cbd5e1" font-size="19" text-anchor="middle">FLIGHT ARC · WIND 12 km/h</text></svg></section>
<div class="grid">
<section class="card"><h2 data-i="input"></h2><textarea id="inp">{
 &quot;items&quot;: [
  {
   &quot;name&quot;: &quot;Vertical stack strike&quot;,
   &quot;success&quot;: 0.82,
   &quot;distance_m&quot;: 18,
   &quot;wind_kmh&quot;: 10,
   &quot;difficulty&quot;: 4
  },
  {
   &quot;name&quot;: &quot;Horizontal flow reset&quot;,
   &quot;success&quot;: 0.9,
   &quot;distance_m&quot;: 9,
   &quot;wind_kmh&quot;: 12,
   &quot;difficulty&quot;: 3
  },
  {
   &quot;name&quot;: &quot;Huck to the end zone&quot;,
   &quot;success&quot;: 0.48,
   &quot;distance_m&quot;: 38,
   &quot;wind_kmh&quot;: 14,
   &quot;difficulty&quot;: 8
  },
  {
   &quot;name&quot;: &quot;Break-side flick&quot;,
   &quot;success&quot;: 0.66,
   &quot;distance_m&quot;: 14,
   &quot;wind_kmh&quot;: 16,
   &quot;difficulty&quot;: 6
  }
 ]
}</textarea>
<button class="btn" id="run" data-i="run"></button><button class="btn ghost" id="demo" data-i="demo"></button></section>
<section class="card"><h2 data-i="results"></h2><div id="out"></div></section>
</div><footer data-i="footer"></footer></div>
<script>
var I18N={"en": {"sub": "Local and private · 127.0.0.1 only", "demo": "Load demo", "run": "Run plan", "input": "Items (JSON)", "results": "Results", "score": "Score", "average": "Average", "best": "Best", "items": "Items", "empty": "Run the demo or paste your JSON.", "footer": "Zero dependencies · no network · your data stays on this machine", "hero": "At a glance", "title": "Ultimate Frisbee Playbook", "slogan": "Cuts, stacks and throws that hold in the wind."}, "pt": {"sub": "Local e privado · só 127.0.0.1", "demo": "Carregar demo", "run": "Executar plano", "input": "Itens (JSON)", "results": "Resultados", "score": "Nota", "average": "Média", "best": "Melhor", "items": "Itens", "empty": "Execute a demo ou cole seu JSON.", "footer": "Zero dependências · sem rede · seus dados ficam nesta máquina", "hero": "Resumo visual", "title": "Playbook de Ultimate Frisbee", "slogan": "Cortes, stacks e lançamentos que aguentam o vento."}, "es": {"sub": "Local y privado · solo 127.0.0.1", "demo": "Cargar demo", "run": "Ejecutar plan", "input": "Elementos (JSON)", "results": "Resultados", "score": "Nota", "average": "Media", "best": "Mejor", "items": "Elementos", "empty": "Ejecuta la demo o pega tu JSON.", "footer": "Cero dependencias · sin red · tus datos quedan en esta máquina", "hero": "Resumen visual", "title": "Playbook de Ultimate Frisbee", "slogan": "Cortes, stacks y lanzamientos que aguantan el viento."}};
var lang=localStorage.getItem('ara1795-lang')||'en'; if(!I18N[lang]) lang='en';
function apply(l){lang=l;localStorage.setItem('ara1795-lang',l);document.documentElement.lang=l;
 document.querySelectorAll('[data-i]').forEach(function(e){e.textContent=I18N[l][e.getAttribute('data-i')]||'';});
 document.querySelectorAll('[data-lang]').forEach(function(b){b.className=b.getAttribute('data-lang')===l?'on':'';});
 if(!window._done) document.getElementById('out').textContent=I18N[l].empty;}
document.querySelectorAll('[data-lang]').forEach(function(b){b.onclick=function(){apply(b.getAttribute('data-lang'));};});
function render(d){window._done=true;var t=I18N[lang];var h='<div class="big">'+d.average+'</div><p>'+t.average+' · '+t.items+': '+d.count+' · '+t.best+': <b>'+d.best+'</b></p>';
 d.items.forEach(function(r){h+='<div class="row"><span>'+r.name+'</span><b>'+r.score+'</b></div><div class="bar"><i style="width:'+r.score+'%"></i></div><p class="sub">'+t.score+' · '+r.verdict+'</p>';});
 document.getElementById('out').innerHTML=h;}
document.getElementById('demo').onclick=function(){fetch('/api/demo').then(function(r){return r.json();}).then(render);};
document.getElementById('run').onclick=function(){fetch('/api/playbook',{method:'POST',headers:{'Content-Type':'application/json'},body:document.getElementById('inp').value}).then(function(r){return r.json();}).then(function(d){if(d.error){document.getElementById('out').textContent=d.error;}else render(d);});};
apply(lang);
</script></body></html>"##;
