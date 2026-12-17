//! Trilingual page for ARA 1227 (EN default, PT, ES) — burnt-orange OEE panel.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1227 — Industrial Production Panel</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#7c2d12,transparent),radial-gradient(820px 520px at 112% 112%,#431407,transparent),#160a03;color:#fff7ed}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ffedd5;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#c2410c,#ea580c);color:#fff7ed}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#e7c9a9;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:28px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 18px 50px rgba(0,0,0,.35)}
.hero{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:20px;align-items:center}
.dial{--v:0;--c:#ea580c;width:230px;height:230px;max-width:80vw;aspect-ratio:1;margin:auto;border-radius:50%;display:grid;place-items:center;background:conic-gradient(var(--c) calc(var(--v)*1%),rgba(255,255,255,.13) 0);box-shadow:0 0 44px rgba(234,88,12,.45)}
.dial .hole{width:72%;height:72%;border-radius:50%;background:#200e04;display:grid;place-items:center;text-align:center;padding:10px}
.dial b{font-size:clamp(34px,6vw,52px);line-height:1}.dial small{color:#fdba74;font-weight:800;letter-spacing:.12em}
.factors{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:14px}
.factor{text-align:center}.factor .dial{width:132px;height:132px}.factor .dial b{font-size:28px}
.factor p{margin:10px 0 0;color:#fed7aa;font-weight:700;overflow-wrap:anywhere}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:12px}
.stat{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:14px;min-width:0}
.stat small{color:#fdba74;font-weight:800;text-transform:uppercase;letter-spacing:.06em;overflow-wrap:anywhere}
.stat b{display:block;font-size:30px;margin-top:6px;overflow-wrap:anywhere}
.bar{height:16px;border-radius:99px;background:rgba(255,255,255,.15);overflow:hidden;margin-top:8px}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#c2410c,#f59e0b)}
.rows{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:14px}
.row{padding:16px;border-radius:20px;background:rgba(255,255,255,.06);cursor:pointer;border:2px solid transparent;min-width:0}
.row.sel{border-color:#ea580c;box-shadow:0 0 22px rgba(234,88,12,.4)}
.row b{font-size:34px;display:block;margin:6px 0}.row span{color:#e7c9a9;overflow-wrap:anywhere}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#1c0d03;color:#fff7ed;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#c2410c,#ea580c);color:#fff7ed;cursor:pointer;margin-top:12px}
.note{color:#d6b48c;font-size:14px;line-height:1.55;margin-top:16px}
ul{line-height:1.7}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1227 · OEE</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2><span data-i18n="hero"></span> — <span id="selname">–</span></h2>
<div class="hero">
<div class="dial" id="bigdial"><div class="hole"><div><b id="bigval">–</b><br><small data-i18n="oee"></small><br><span id="bigstatus"></span></div></div></div>
<div class="factors" id="factors"></div>
<div class="stats" id="stats"></div>
</div>
<p><strong data-i18n="attainment"></strong> <span id="attval"></span></p>
<div class="bar"><i id="attbar"></i></div>
<h3><span data-i18n="bottleneck"></span>: <span id="bn"></span></h3>
<h3 data-i18n="actions"></h3><ul id="acts"></ul></section>
<section class="card"><h2 data-i18n="ranking"></h2><p class="note" id="summary"></p><div class="rows" id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Industrial Production Panel",subtitle:"A burnt-orange OEE panel for the shop floor: availability × performance × quality per line and shift, produced vs target, scrap and downtime — private and offline.",hero:"OEE panel",availability:"Availability",performance:"Performance",quality:"Quality",oee:"OEE",produced:"Produced",goodunits:"Good units",scrap:"Scrap",downtime:"Downtime",target:"Target",attainment:"Target attainment",bottleneck:"Bottleneck",actions:"Suggested actions",ranking:"Lines and shifts by OEE",try:"Panel your lines",tryhint:"Paste JSON like the example ({\"lines\":[...]}) with planned/downtime minutes, ideal rate, produced, good and target.",analyze:"Build panel",limits:"Honest limits: OEE here follows the classic availability × performance × quality formula from numbers you provide (performance capped at 100%). It does not connect to machines, PLCs or MES systems and does not replace production engineering judgement.",ok:"Panel updated.",err:"Invalid JSON or values.",minutes:"min",units:"units",mean:"Mean OEE",best:"Best",worst:"Worst",st_world_class:"world class",st_good:"good",st_fair:"fair",st_critical:"critical",cut_changeover:"Cut changeover time (SMED)",plan_maintenance:"Plan preventive maintenance windows",log_stops:"Log every stop with a reason code",check_speed_losses:"Check minor stops and speed losses",feed_material:"Guarantee material feed to the line",train_operators:"Train operators on standard work",inspect_first_piece:"Inspect first piece after each setup",root_cause_scrap:"Root-cause the top scrap defect",calibrate_sensors:"Calibrate sensors and gauges"},
pt:{title:"Painel de Produção Industrial",subtitle:"Painel OEE laranja queimado para o chão de fábrica: disponibilidade × performance × qualidade por linha e turno, produzido vs meta, refugo e paradas — privado e offline.",hero:"Painel OEE",availability:"Disponibilidade",performance:"Performance",quality:"Qualidade",oee:"OEE",produced:"Produzido",goodunits:"Peças boas",scrap:"Refugo",downtime:"Paradas",target:"Meta",attainment:"Atingimento da meta",bottleneck:"Gargalo",actions:"Ações sugeridas",ranking:"Linhas e turnos por OEE",try:"Monte o painel das suas linhas",tryhint:"Cole JSON como o exemplo ({\"lines\":[...]}) com minutos planejados/de parada, ritmo ideal, produzido, peças boas e meta.",analyze:"Montar painel",limits:"Limites honestos: o OEE aqui segue a fórmula clássica disponibilidade × performance × qualidade a partir dos números que você fornece (performance limitada a 100%). Não conecta em máquinas, CLPs ou sistemas MES e não substitui o julgamento da engenharia de produção.",ok:"Painel atualizado.",err:"JSON ou valores inválidos.",minutes:"min",units:"un",mean:"OEE médio",best:"Melhor",worst:"Pior",st_world_class:"classe mundial",st_good:"bom",st_fair:"regular",st_critical:"crítico",cut_changeover:"Reduzir tempo de setup (SMED)",plan_maintenance:"Planejar janelas de manutenção preventiva",log_stops:"Registrar cada parada com código de motivo",check_speed_losses:"Checar microparadas e perdas de velocidade",feed_material:"Garantir alimentação de material da linha",train_operators:"Treinar operadores no trabalho padrão",inspect_first_piece:"Inspecionar a primeira peça após cada setup",root_cause_scrap:"Causa-raiz do principal defeito de refugo",calibrate_sensors:"Calibrar sensores e instrumentos"},
es:{title:"Panel de Producción Industrial",subtitle:"Panel OEE naranja quemado para la planta: disponibilidad × rendimiento × calidad por línea y turno, producido vs meta, desperdicio y paradas — privado y sin conexión.",hero:"Panel OEE",availability:"Disponibilidad",performance:"Rendimiento",quality:"Calidad",oee:"OEE",produced:"Producido",goodunits:"Piezas buenas",scrap:"Desperdicio",downtime:"Paradas",target:"Meta",attainment:"Cumplimiento de la meta",bottleneck:"Cuello de botella",actions:"Acciones sugeridas",ranking:"Líneas y turnos por OEE",try:"Arma el panel de tus líneas",tryhint:"Pega JSON como el ejemplo ({\"lines\":[...]}) con minutos planificados/de parada, ritmo ideal, producido, piezas buenas y meta.",analyze:"Armar panel",limits:"Límites honestos: el OEE aquí sigue la fórmula clásica disponibilidad × rendimiento × calidad a partir de los números que aportas (rendimiento limitado al 100%). No se conecta a máquinas, PLC ni sistemas MES y no sustituye el criterio de ingeniería de producción.",ok:"Panel actualizado.",err:"JSON o valores no válidos.",minutes:"min",units:"uds.",mean:"OEE medio",best:"Mejor",worst:"Peor",st_world_class:"clase mundial",st_good:"bueno",st_fair:"regular",st_critical:"crítico",cut_changeover:"Reducir el tiempo de cambio (SMED)",plan_maintenance:"Planificar ventanas de mantenimiento preventivo",log_stops:"Registrar cada parada con código de motivo",check_speed_losses:"Revisar microparadas y pérdidas de velocidad",feed_material:"Garantizar la alimentación de material",train_operators:"Capacitar operadores en trabajo estándar",inspect_first_piece:"Inspeccionar la primera pieza tras cada ajuste",root_cause_scrap:"Causa raíz del principal defecto",calibrate_sensors:"Calibrar sensores e instrumentos"}};
let lang=localStorage.getItem("ara1227-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
const pct=v=>(v*100).toFixed(1)+"%";
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],p=data.ranking[sel];
 document.getElementById("selname").textContent=p.line+" · "+p.shift;
 const big=document.getElementById("bigdial");big.style.setProperty("--v",p.oee*100);
 document.getElementById("bigval").textContent=pct(p.oee);
 document.getElementById("bigstatus").textContent=t["st_"+p.status];
 document.getElementById("factors").innerHTML=["availability","performance","quality"].map(k=>
  '<div class="factor"><div class="dial" style="--v:'+(p[k]*100)+'"><div class="hole"><b>'+pct(p[k])+'</b></div></div><p>'+t[k]+'</p></div>').join("");
 const st=[[t.produced,p.produced+" "+t.units],[t.target,p.target+" "+t.units],[t.goodunits,p.good+" "+t.units],[t.scrap,p.scrap+" "+t.units],[t.downtime,p.downtime_minutes+" "+t.minutes]];
 document.getElementById("stats").innerHTML=st.map(x=>'<div class="stat"><small>'+x[0]+'</small><b>'+x[1]+'</b></div>').join("");
 document.getElementById("attval").textContent=pct(p.attainment);
 document.getElementById("attbar").style.width=Math.min(100,p.attainment*100)+"%";
 document.getElementById("bn").textContent=t[p.bottleneck];
 document.getElementById("acts").innerHTML=p.actions.map(x=>"<li>"+t[x]+"</li>").join("");
 document.getElementById("summary").textContent=t.mean+" "+pct(data.mean_oee)+" · "+t.best+" "+data.best+" · "+t.worst+" "+data.worst;
 document.getElementById("rows").innerHTML=data.ranking.map((r,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><span>'+r.line+" · "+r.shift+'</span><b>'+pct(r.oee)+'</b><span>'+t["st_"+r.status]+" · "+t.attainment+" "+pct(r.attainment)+'</span><div class="bar"><i style="width:'+(r.oee*100)+'%"></i></div></div>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1227-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/panel",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({lines:[{line:"Line A",shift:"Morning",planned_minutes:480,downtime_minutes:28,ideal_rate:12,produced:5250,good:5145,target:5400}]},null,2);
apply();
</script></body></html>
"##;
