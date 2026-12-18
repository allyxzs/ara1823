//! Trilingual page (EN default / PT / ES).
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1823 — Boat and Ferry Planner</title><style>
*{box-sizing:border-box}body{margin:0;font-family:Inter,system-ui,-apple-system,'Segoe UI',sans-serif;background:radial-gradient(900px 520px at 12% -10%,#38bdf833,transparent 60%),radial-gradient(800px 500px at 95% 110%,#2dd4bf33,transparent 55%),#070d18;color:#eef6ff;min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:26px 20px 46px}
.top{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:8px;align-items:center;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:8px 14px;backdrop-filter:blur(10px)}
.lang button{border:0;cursor:pointer;border-radius:999px;padding:7px 16px;font-weight:800;background:transparent;color:#cfe6ff}
.lang button.on{background:#38bdf8;color:#10131a}
h1{font-size:clamp(28px,4.6vw,46px);margin:20px 0 6px;letter-spacing:-.02em}
.sub{color:#b9d2ea;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:1fr 1fr;gap:18px;margin-top:22px}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:20px;backdrop-filter:blur(12px);box-shadow:0 24px 60px rgba(0,0,0,.35)}
.hero svg{width:100%;height:320px}
.tag{color:#38bdf8;font-weight:800;text-transform:uppercase;letter-spacing:.14em;font-size:12px}
textarea{width:100%;min-height:230px;border-radius:16px;border:1px solid rgba(255,255,255,.18);background:rgba(3,8,16,.72);color:#e8f4ff;padding:14px;font-family:ui-monospace,Menlo,monospace;font-size:13px;line-height:1.5}
input[type=range]{width:100%;accent-color:#38bdf8;height:34px}
.btns{display:flex;flex-wrap:wrap;gap:10px;margin-top:12px}
button.act{border:0;cursor:pointer;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(120deg,#38bdf8,#2dd4bf);color:#0c1210}
button.ghost{background:rgba(255,255,255,.09);color:#eaf5ff;border:1px solid rgba(255,255,255,.2)}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
.metric{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:14px}
.metric b{display:block;font-size:30px;color:#38bdf8;margin-top:4px}
.metric span{color:#b9d2ea;font-size:13px}
table{width:100%;border-collapse:collapse;font-size:14px}th,td{padding:9px 8px;text-align:left;border-bottom:1px solid rgba(255,255,255,.1);overflow-wrap:anywhere}
th{color:#38bdf8}.warn{background:rgba(248,113,113,.13);border:1px solid rgba(248,113,113,.4);border-radius:16px;padding:12px 14px;margin:8px 0}
.okbox{background:rgba(74,222,128,.12);border:1px solid rgba(74,222,128,.35);border-radius:16px;padding:12px 14px}
.verdict{font-size:26px;font-weight:900;color:#38bdf8}
.foot{color:#93aec9;font-size:13px;line-height:1.6;margin-top:20px}
@media(max-width:820px){.grid{grid-template-columns:1fr!important}.hero{min-height:0!important}}
.grid{grid-template-columns:1fr}.hero{min-height:300px}.hero svg{height:240px}.metrics{grid-template-columns:repeat(auto-fit,minmax(170px,1fr))}
</style></head><body><div class="wrap">
<div class="top"><span class="pill">● ARA 1823 · 127.0.0.1:18230</span>
<span class="pill lang" role="group" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></span></div>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="desc"></p><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card hero"><div class="tag" data-i18n="hero"></div><svg viewBox="0 0 800 430" role="img"><path d="M150 250 L650 250 L590 330 L220 330 Z" fill="rgba(255,255,255,.09)" stroke="#38bdf8" stroke-width="5"/><rect x="250" y="170" width="300" height="80" rx="18" fill="rgba(255,255,255,.1)" stroke="#2dd4bf" stroke-width="4"/><rect x="330" y="105" width="140" height="65" rx="14" fill="none" stroke="#fff" stroke-opacity=".55" stroke-width="4"/><path d="M285 195 h34 M345 195 h34 M405 195 h34 M465 195 h34" stroke="#38bdf8" stroke-width="12" stroke-linecap="round"/><path d="M60 365 Q160 330 260 365 T460 365 T660 365 T820 365" fill="none" stroke="#38bdf8" stroke-width="7"/><path d="M40 400 Q150 368 260 400 T480 400 T700 400" fill="none" stroke="#2dd4bf" stroke-width="6" opacity=".7"/><circle cx="120" cy="95" r="30" fill="#38bdf8"/><path d="M650 80 q40 -34 84 0 q-42 10 -84 0 M690 118 q34 -28 72 0 q-36 9 -72 0" fill="none" stroke="#fff" stroke-opacity=".7" stroke-width="5"/></svg><p class="sub" data-i18n="hero_label"></p></section>
<section class="card"><div class="tag" data-i18n="controls"></div><p class="sub" data-i18n="input"></p>
<label><span data-i18n="slider"></span>: <b id="sliderval"></b></label>
<input type="range" id="slider">
<textarea id="input" spellcheck="false"></textarea>
<div class="btns"><button class="act" id="analyze" data-i18n="analyze"></button><button class="act ghost" id="demo" data-i18n="demo"></button></div>
<p class="sub" id="msg"></p></section>
<section class="card"><div class="tag" data-i18n="results"></div>
<p><span data-i18n="verdict"></span>: <span class="verdict" id="verdict">—</span></p>
<div class="tag" data-i18n="metrics"></div><div class="metrics" id="metrics"></div>
<div class="tag" style="margin-top:16px" data-i18n="warnings"></div><div id="warnings"></div></section>
<section class="card"><div class="tag" data-i18n="rows"></div><div style="overflow-x:auto"><table id="rows"></table></div></section>
</div>
<p class="foot"><b data-i18n="limits"></b>: <span data-i18n="limits_text"></span><br><span data-i18n="privacy"></span></p>
</div><script>
const I18N={"en": {"subtitle": "Local planner — your data never leaves this machine.", "hero": "Route board", "controls": "Your plan (JSON)", "input": "Edit the JSON, move the slider, then analyze.", "analyze": "Analyze", "demo": "Load demo", "results": "Results", "metrics": "Key numbers", "warnings": "Warnings", "rows": "Details", "limits": "Honest limits", "privacy": "Private by design: 127.0.0.1 only, no cloud, no telemetry, no CDN.", "loading": "Analyzing…", "error": "Could not analyze: ", "verdict": "Verdict", "none": "No warnings. Nice and clear.", "language": "Language", "v_ready": "Ready", "v_caution": "Caution", "v_blocked": "Blocked", "v_go": "Go", "v_no_go": "No-go", "v_feasible": "Feasible", "v_none_feasible": "No feasible option", "s_ok": "OK", "s_blocked": "Blocked", "s_caution": "Caution", "s_feasible": "Feasible", "s_missed": "Missed", "s_too_small": "Too small", "s_above_skill": "Above skill", "s_tight": "Tight", "s_best": "Best", "title": "ARA 1823 — Boat and Ferry Planner", "hero_label": "Ferry wake lines · port to port", "slider": "Vehicle height (m)", "limits_text": "Times and deck limits are the ones you enter; it has no live timetables, weather or operator rules. Confirm boarding deadlines and vehicle limits with the ferry operator.", "desc": "Checks ferry crossings against your arrival at port and your vehicle size: boarding deadline, slack minutes, deck height/length fit, arrival time and fare.", "m_feasible": "Feasible crossings", "m_best_arrival_min": "Earliest arrival (min)", "m_min_fare": "Cheapest feasible fare", "m_max_slack_min": "Best slack (min)", "w_missed_checkin": "A crossing's check-in closes before you reach port.", "w_deck_too_small": "Your vehicle does not fit a crossing's deck.", "w_no_feasible": "No crossing works with these inputs.", "r_name": "Crossing", "r_depart_min": "Departs (min)", "r_deadline_min": "Boarding deadline", "r_slack_min": "Slack (min)", "r_arrival_min": "Arrival (min)", "r_fare": "Fare", "r_status": "Status"}, "pt": {"subtitle": "Planejador local — seus dados nunca saem desta máquina.", "hero": "Painel da rota", "controls": "Seu plano (JSON)", "input": "Edite o JSON, mova o controle e analise.", "analyze": "Analisar", "demo": "Carregar demo", "results": "Resultados", "metrics": "Números-chave", "warnings": "Alertas", "rows": "Detalhes", "limits": "Limites honestos", "privacy": "Privado por desenho: só 127.0.0.1, sem nuvem, sem telemetria, sem CDN.", "loading": "Analisando…", "error": "Não foi possível analisar: ", "verdict": "Veredito", "none": "Sem alertas. Tudo claro.", "language": "Idioma", "v_ready": "Pronto", "v_caution": "Cuidado", "v_blocked": "Bloqueado", "v_go": "Pode ir", "v_no_go": "Não vá", "v_feasible": "Viável", "v_none_feasible": "Nenhuma opção viável", "s_ok": "OK", "s_blocked": "Bloqueado", "s_caution": "Cuidado", "s_feasible": "Viável", "s_missed": "Perdido", "s_too_small": "Pequeno demais", "s_above_skill": "Acima do nível", "s_tight": "Apertado", "s_best": "Melhor", "title": "ARA 1823 — Planejador de Barcos e Balsas", "hero_label": "Esteiras da balsa · porto a porto", "slider": "Altura do veículo (m)", "limits_text": "Horários e limites de convés são os que você digita; não há tabelas ao vivo, clima nem regras da operadora. Confirme prazos e limites do veículo com a operadora da balsa.", "desc": "Confere travessias de balsa contra sua chegada ao porto e o tamanho do veículo: prazo de embarque, folga em minutos, encaixe de altura/comprimento no convés, chegada e tarifa.", "m_feasible": "Travessias viáveis", "m_best_arrival_min": "Chegada mais cedo (min)", "m_min_fare": "Menor tarifa viável", "m_max_slack_min": "Melhor folga (min)", "w_missed_checkin": "O check-in de uma travessia fecha antes de você chegar ao porto.", "w_deck_too_small": "Seu veículo não cabe no convés de uma travessia.", "w_no_feasible": "Nenhuma travessia funciona com esses dados.", "r_name": "Travessia", "r_depart_min": "Saída (min)", "r_deadline_min": "Prazo de embarque", "r_slack_min": "Folga (min)", "r_arrival_min": "Chegada (min)", "r_fare": "Tarifa", "r_status": "Estado"}, "es": {"subtitle": "Planificador local — tus datos nunca salen de esta máquina.", "hero": "Panel de la ruta", "controls": "Tu plan (JSON)", "input": "Edita el JSON, mueve el control y analiza.", "analyze": "Analizar", "demo": "Cargar demo", "results": "Resultados", "metrics": "Números clave", "warnings": "Avisos", "rows": "Detalles", "limits": "Límites honestos", "privacy": "Privado por diseño: solo 127.0.0.1, sin nube, sin telemetría, sin CDN.", "loading": "Analizando…", "error": "No se pudo analizar: ", "verdict": "Veredicto", "none": "Sin avisos. Todo claro.", "language": "Idioma", "v_ready": "Listo", "v_caution": "Precaución", "v_blocked": "Bloqueado", "v_go": "Adelante", "v_no_go": "No salir", "v_feasible": "Viable", "v_none_feasible": "Ninguna opción viable", "s_ok": "OK", "s_blocked": "Bloqueado", "s_caution": "Precaución", "s_feasible": "Viable", "s_missed": "Perdido", "s_too_small": "Demasiado pequeño", "s_above_skill": "Sobre el nivel", "s_tight": "Justo", "s_best": "Mejor", "title": "ARA 1823 — Planificador de Barcos y Ferrys", "hero_label": "Estelas del ferry · puerto a puerto", "slider": "Altura del vehículo (m)", "limits_text": "Los horarios y límites de cubierta son los que escribes; no hay horarios en vivo, clima ni reglas del operador. Confirma plazos y límites del vehículo con el operador del ferry.", "desc": "Comprueba travesías en ferry según tu llegada al puerto y el tamaño del vehículo: plazo de embarque, margen en minutos, ajuste de altura/longitud en cubierta, llegada y tarifa.", "m_feasible": "Travesías viables", "m_best_arrival_min": "Llegada más temprana (min)", "m_min_fare": "Tarifa viable más baja", "m_max_slack_min": "Mejor margen (min)", "w_missed_checkin": "El check-in de una travesía cierra antes de que llegues al puerto.", "w_deck_too_small": "Tu vehículo no cabe en la cubierta de una travesía.", "w_no_feasible": "Ninguna travesía funciona con estos datos.", "r_name": "Travesía", "r_depart_min": "Salida (min)", "r_deadline_min": "Plazo de embarque", "r_slack_min": "Margen (min)", "r_arrival_min": "Llegada (min)", "r_fare": "Tarifa", "r_status": "Estado"}};const DEMO={"vehicle_height_m": 2.6, "vehicle_length_m": 5.2, "arrive_port_min": 420, "crossings": [{"name": "Aurora 07:30", "depart_min": 450, "duration_min": 95, "checkin_lead_min": 45, "deck_height_m": 3.0, "deck_length_m": 6.0, "fare": 120}, {"name": "Brisa 09:00", "depart_min": 540, "duration_min": 80, "checkin_lead_min": 40, "deck_height_m": 2.4, "deck_length_m": 5.5, "fare": 95}, {"name": "Maré 11:15", "depart_min": 675, "duration_min": 110, "checkin_lead_min": 60, "deck_height_m": 4.2, "deck_length_m": 9.0, "fare": 150}, {"name": "Noturna 22:00", "depart_min": 1320, "duration_min": 420, "checkin_lead_min": 90, "deck_height_m": 4.5, "deck_length_m": 10.0, "fare": 260}]};const SLIDER={"path": "vehicle_height_m", "min": 1.8, "max": 4.2, "step": 0.1};const API="/api/plan";
let lang=localStorage.getItem("ara1823-lang")||"en";if(!I18N[lang])lang="en";
const $=id=>document.getElementById(id);
function t(k){return (I18N[lang]&&I18N[lang][k])||I18N.en[k]||k}
function applyLang(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;localStorage.setItem("ara1823-lang",lang);
document.querySelectorAll("[data-i18n]").forEach(el=>{el.textContent=t(el.getAttribute("data-i18n"))});
document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.getAttribute("data-lang")===lang));
if(window.__last)render(window.__last)}
document.querySelectorAll("[data-lang]").forEach(b=>b.addEventListener("click",()=>{lang=b.getAttribute("data-lang");applyLang()}));
function syncSlider(){try{const o=JSON.parse($("input").value);o[SLIDER.path]=Number($("slider").value);$("input").value=JSON.stringify(o,null,2);$("sliderval").textContent=$("slider").value}catch(e){}}
$("slider").min=SLIDER.min;$("slider").max=SLIDER.max;$("slider").step=SLIDER.step;$("slider").value=DEMO[SLIDER.path];
$("slider").addEventListener("input",syncSlider);
function loadDemo(){$("input").value=JSON.stringify(DEMO,null,2);$("slider").value=DEMO[SLIDER.path];$("sliderval").textContent=DEMO[SLIDER.path]}
$("demo").addEventListener("click",()=>{loadDemo();analyze()});
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;")}
function render(r){window.__last=r;$("verdict").textContent=t("v_"+r.verdict);
$("metrics").innerHTML=r.metrics.map(m=>'<div class="metric"><span>'+esc(t("m_"+m.key))+'</span><b>'+esc(m.value)+(m.unit?' <small>'+esc(m.unit)+'</small>':'')+'</b></div>').join("");
$("warnings").innerHTML=r.warnings.length?r.warnings.map(w=>'<div class="warn">'+esc(t(w))+'</div>').join(""):'<div class="okbox">'+esc(t("none"))+'</div>';
if(r.rows.length){const keys=Object.keys(r.rows[0]);
$("rows").innerHTML="<tr>"+keys.map(k=>"<th>"+esc(t("r_"+k))+"</th>").join("")+"</tr>"+r.rows.map(row=>"<tr>"+keys.map(k=>"<td>"+esc(k==="status"?t("s_"+row[k]):row[k])+"</td>").join("")+"</tr>").join("")}}
async function analyze(){$("msg").textContent=t("loading");
try{const body=$("input").value;JSON.parse(body);
const res=await fetch(API,{method:"POST",headers:{"Content-Type":"application/json"},body:body});
const data=await res.json();if(!res.ok)throw new Error(data.error||res.status);
$("msg").textContent="";render(data)}catch(e){$("msg").textContent=t("error")+e.message}}
$("analyze").addEventListener("click",analyze);
loadDemo();applyLang();analyze();
</script></body></html>
"##;
