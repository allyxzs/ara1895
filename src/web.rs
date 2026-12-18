//! Trilingual page (EN default, PT, ES).
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1895 — Coffee Origin Trip Planner</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:radial-gradient(900px 520px at 10% -10%,#7c2d12,transparent),radial-gradient(820px 520px at 112% 112%,#4c0519,transparent),#160b04;color:#f8fafc}
.wrap{max-width:1200px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e2e8f0;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#fb923c,#f43f5e);color:#111827}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px;letter-spacing:-.02em}.sub{color:#cbd5e1;max-width:760px;line-height:1.55}
.panel{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:28px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 24px 60px rgba(0,0,0,.35)}
.stats{display:flex;flex-wrap:wrap;gap:14px;margin-top:18px}.stat{flex:1 1 160px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:24px;padding:16px 20px;backdrop-filter:blur(12px)}
.stat small{color:#fb923c;font-weight:800;text-transform:uppercase;letter-spacing:.08em;font-size:12px}.stat b{display:block;font-size:clamp(26px,4vw,40px);margin-top:4px}
.cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:14px;margin-top:14px}
.carditem{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);cursor:pointer;transition:transform .15s,border-color .15s;color:#f8fafc;text-decoration:none;display:block}
.carditem:hover{transform:translateY(-3px);border-color:#fb923c}.carditem.sel{border-color:#fb923c;box-shadow:0 0 0 2px #fb923c inset}
.carditem h3{margin:8px 0 4px;font-size:19px}.carditem p{margin:4px 0;color:#cbd5e1;line-height:1.5;font-size:14px}
.badge{display:inline-block;border-radius:999px;padding:4px 12px;font-size:12px;font-weight:800;background:linear-gradient(90deg,#fb923c,#f43f5e);color:#111827}
.big{font-size:30px;font-weight:800;color:#fb923c}
input[type=search]{width:100%;padding:14px 18px;border-radius:999px;border:1px solid rgba(255,255,255,.22);background:rgba(0,0,0,.35);color:#f8fafc;font-size:16px;margin-top:12px}
textarea{width:100%;min-height:130px;border-radius:18px;border:1px solid rgba(255,255,255,.2);background:rgba(0,0,0,.4);color:#f8fafc;padding:14px;font-family:ui-monospace,monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#fb923c,#f43f5e);color:#111827;cursor:pointer;margin-top:12px}
.note{color:#a8b6c8;font-size:14px;line-height:1.6;margin-top:16px}.detail{border-left:5px solid #fb923c;padding:6px 0 6px 18px;margin-top:14px;line-height:1.6;color:#e2e8f0}
.grid{display:grid;grid-template-columns:370px 1fr;gap:18px}@media(max-width:820px){.grid{grid-template-columns:1fr}}.hero{position:sticky;top:18px}@media(max-width:820px){.hero{position:static}}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1895</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="stats" id="stats"></div>
<div class="grid">
<section class="panel hero"><h2 data-i18n="hero"></h2><svg viewBox="0 0 340 300" width="100%" role="img" aria-label="coffee cherry branch"><path d="M30 285 Q150 170 315 40" stroke="#a16207" stroke-width="9" fill="none" stroke-linecap="round"/><ellipse cx="110" cy="150" rx="52" ry="20" fill="#22c55e" opacity=".85" transform="rotate(-35 110 150)"/><ellipse cx="215" cy="95" rx="48" ry="18" fill="#16a34a" opacity=".85" transform="rotate(-25 215 95)"/><ellipse cx="80" cy="225" rx="44" ry="17" fill="#15803d" opacity=".8" transform="rotate(-40 80 225)"/><circle cx="95" cy="228" r="24" fill="#dc2626"/><circle cx="150" cy="178" r="27" fill="#fb923c"/><circle cx="205" cy="128" r="23" fill="#dc2626"/><circle cx="258" cy="84" r="20" fill="#f43f5e"/><circle cx="300" cy="48" r="15" fill="#fb923c"/><text x="30" y="34" fill="#fdba74" font-size="17" font-weight="800">MAY - SEP · HARVEST</text></svg><div class="detail" id="detail"></div></section>
<section class="panel"><h2 data-i18n="items"></h2>
<input type="search" id="search"><div class="pill" id="pills" style="margin-top:12px"></div>
<p class="note" id="showing"></p><div class="cards" id="cards"></div></section>
</div>
<section class="panel"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"all": "All", "search_ph": "Search…", "showing": "Showing", "detail": "Selected", "detail_hint": "Tap a card to pin its details here.", "try": "Try with your data", "run": "Run locally", "ok": "Updated locally.", "err": "Invalid JSON or values.", "title": "Coffee Origin Trip Planner", "subtitle": "Follow the coffee cherry branch: which farms are in harvest in your travel month, altitude bands, cup scores and visit days — planned locally.", "hero": "Cherry branch · harvest window", "items": "Farms ranked for your month", "tryhint": "Paste JSON like the example ({\"month\":6,\"farms\":[...]}) and plan locally.", "limits": "Honest limits: harvest windows are the typical ranges you provide — real seasons shift with weather and each farm's calendar. Confirm visits, prices and road conditions directly with farms and local guides; this planner books nothing.", "stat_farms": "Farms", "stat_inseason": "In harvest", "stat_days": "Visit days in season", "stat_bestmonth": "Best month", "badge_in_season": "in harvest", "badge_off_season": "off season"}, "pt": {"all": "Todos", "search_ph": "Buscar…", "showing": "Mostrando", "detail": "Selecionado", "detail_hint": "Toque num cartão para fixar os detalhes aqui.", "try": "Teste com seus dados", "run": "Executar localmente", "ok": "Atualizado localmente.", "err": "JSON ou valores inválidos.", "title": "Planejador de Viagem à Origem do Café", "subtitle": "Siga o ramo de cerejas de café: quais fazendas estão em colheita no mês da sua viagem, faixas de altitude, notas de xícara e dias de visita — planejado localmente.", "hero": "Ramo de cerejas · janela de colheita", "items": "Fazendas ordenadas para o seu mês", "tryhint": "Cole JSON como o exemplo ({\"month\":6,\"farms\":[...]}) e planeje localmente.", "limits": "Limites honestos: as janelas de colheita são as faixas típicas que você fornece — safras reais mudam com o clima e o calendário de cada fazenda. Confirme visitas, preços e estradas direto com fazendas e guias locais; este planejador não reserva nada.", "stat_farms": "Fazendas", "stat_inseason": "Em colheita", "stat_days": "Dias de visita na safra", "stat_bestmonth": "Melhor mês", "badge_in_season": "em colheita", "badge_off_season": "fora de safra"}, "es": {"all": "Todos", "search_ph": "Buscar…", "showing": "Mostrando", "detail": "Seleccionado", "detail_hint": "Toca una tarjeta para fijar aquí sus detalles.", "try": "Prueba con tus datos", "run": "Ejecutar localmente", "ok": "Actualizado localmente.", "err": "JSON o valores no válidos.", "title": "Planificador de Viaje al Origen del Café", "subtitle": "Sigue la rama de cerezas de café: qué fincas están en cosecha en el mes de tu viaje, bandas de altitud, puntajes de taza y días de visita — planificado localmente.", "hero": "Rama de cerezas · ventana de cosecha", "items": "Fincas ordenadas para tu mes", "tryhint": "Pega JSON como el ejemplo ({\"month\":6,\"farms\":[...]}) y planifica localmente.", "limits": "Límites honestos: las ventanas de cosecha son los rangos típicos que aportas — las temporadas reales cambian con el clima y el calendario de cada finca. Confirma visitas, precios y caminos directamente con fincas y guías locales; este planificador no reserva nada.", "stat_farms": "Fincas", "stat_inseason": "En cosecha", "stat_days": "Días de visita en cosecha", "stat_bestmonth": "Mejor mes", "badge_in_season": "en cosecha", "badge_off_season": "fuera de cosecha"}};
let lang=localStorage.getItem("ara1895-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=-1,filterBadge="",query="";
function t(k){return I18N[lang][k]||k;}
function badgeLabel(b){return I18N[lang]["badge_"+b]||b;}
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function visible(){if(!data)return[];return data.cards.map(function(c,i){return[c,i];}).filter(function(p){
  const c=p[0]; if(filterBadge&&c.badge!==filterBadge)return false;
  if(query&&(c.title+" "+c.sub+" "+c.detail+" "+c.badge).toLowerCase().indexOf(query)<0)return false; return true;});}
function render(){if(!data)return;
 document.getElementById("stats").innerHTML=data.stats.map(function(s){
   return '<div class="stat"><small>'+esc(t(s.k))+'</small><b>'+esc(s.v)+'</b></div>';}).join("");
 const badges=[]; data.cards.forEach(function(c){if(badges.indexOf(c.badge)<0)badges.push(c.badge);});
 document.getElementById("pills").innerHTML='<button data-b="" class="'+(filterBadge===""?"on":"")+'">'+esc(t("all"))+'</button>'+
   badges.map(function(b){return '<button data-b="'+esc(b)+'" class="'+(filterBadge===b?"on":"")+'">'+esc(badgeLabel(b))+'</button>';}).join("");
 document.querySelectorAll("#pills button").forEach(function(b){b.onclick=function(){filterBadge=b.dataset.b;render();};});
 const vis=visible();
 document.getElementById("showing").textContent=t("showing")+" "+vis.length+" / "+data.cards.length;
 document.getElementById("cards").innerHTML=vis.map(function(p){const c=p[0],i=p[1];
   const inner='<span class="badge">'+esc(badgeLabel(c.badge))+'</span><h3>'+esc(c.title)+'</h3><p>'+esc(c.sub)+'</p><div class="big">'+esc(c.value)+'</div><p>'+esc(c.detail)+'</p>';
   return c.link?'<a class="carditem" href="'+esc(c.link)+'" target="_blank" rel="noreferrer">'+inner+'</a>'
                :'<div class="carditem'+(i===sel?" sel":"")+'" data-i="'+i+'">'+inner+'</div>';}).join("");
 document.querySelectorAll("[data-i]").forEach(function(e){e.onclick=function(){sel=+e.dataset.i;render();};});
 const d=document.getElementById("detail");
 if(sel>=0&&data.cards[sel]){const c=data.cards[sel];
   d.innerHTML="<strong>"+esc(t("detail"))+": "+esc(c.title)+"</strong><br>"+esc(c.sub)+" · "+esc(c.value)+"<br>"+esc(c.detail);}
 else d.textContent=t("detail_hint");}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(function(e){e.textContent=t(e.dataset.i18n);});
 document.getElementById("search").placeholder=t("search_ph");
 document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.dataset.lang===lang);});
 render();}
document.querySelectorAll("[data-lang]").forEach(function(b){b.onclick=function(){lang=b.dataset.lang;localStorage.setItem("ara1895-lang",lang);apply();};});
let timer=null;
document.getElementById("search").addEventListener("input",function(e){query=e.target.value.trim().toLowerCase();
  render();});
document.getElementById("run").onclick=async function(){try{
  const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
  if(!r.ok)throw 0; const d=await r.json(); if(d.cards){data=d;sel=-1;filterBadge="";} render();
  document.getElementById("msg").textContent=t("ok")+(d.count!==undefined?" ("+d.count+")":"");}
 catch(e){document.getElementById("msg").textContent=t("err");}};
fetch("/api/demo").then(function(r){return r.json();}).then(function(d){data=d;apply();});
document.getElementById("input").value="{\n  \"month\": 6,\n  \"farms\": [\n    {\n      \"name\": \"Fazenda Cerrado Alto\",\n      \"region\": \"Cerrado Mineiro\",\n      \"country\": \"Brazil\",\n      \"altitude_m\": 1100,\n      \"harvest_start\": 5,\n      \"harvest_end\": 9,\n      \"process\": \"natural\",\n      \"visit_days\": 2,\n      \"cup_score\": 86\n    },\n    {\n      \"name\": \"Sítio Sul de Minas\",\n      \"region\": \"Sul de Minas\",\n      \"country\": \"Brazil\",\n      \"altitude_m\": 1000,\n      \"harvest_start\": 5,\n      \"harvest_end\": 9,\n      \"process\": \"honey\",\n      \"visit_days\": 2,\n      \"cup_score\": 85\n    }\n  ]\n}";
apply();
</script></body></html>
"##;
