//! Trilingual page for ARA 1067 (EN default, PT, ES): schematic transit map hero.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1067 — Public Transport Atlas</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -10%,#0a3d55,transparent),radial-gradient(820px 520px at 112% 112%,#062a3d,transparent),#03101a;color:#e8f8ff}
.wrap{max-width:1200px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(63,208,255,.28);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#c9efff;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#3fd0ff,#7ef0c1);color:#03222f}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#a8d8ec;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(63,208,255,.22);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;min-width:0}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px;margin-top:18px}
.stat{background:rgba(255,255,255,.06);border:1px solid rgba(63,208,255,.22);border-radius:22px;padding:16px;min-width:0}
.stat small{color:#3fd0ff;font-weight:800;letter-spacing:.06em;text-transform:uppercase}
.stat b{display:block;font-size:clamp(26px,4vw,40px);margin-top:6px;overflow-wrap:anywhere}
.hero{display:grid;grid-template-columns:minmax(0,1.7fr) minmax(240px,1fr);gap:18px;align-items:start}
@media(max-width:820px){.hero{grid-template-columns:minmax(0,1fr)}}
#map{width:100%;height:auto;display:block;border-radius:20px;background:rgba(2,18,28,.65)}
#map circle.st{cursor:pointer;stroke:#e8f8ff;stroke-width:.55}
#map circle.st.sel{stroke:#fff;stroke-width:1.15}
#map text{font-family:system-ui,sans-serif;fill:#d9f4ff}
#map text.zone{fill:#3fd0ff;font-weight:800;letter-spacing:.14em;cursor:pointer}
.dim{opacity:.16}
.filters{display:flex;flex-wrap:wrap;gap:10px;align-items:center;margin:14px 0}
input[type=search]{flex:1 1 200px;min-width:0;border-radius:999px;border:1px solid rgba(63,208,255,.35);background:#041824;color:#e8f8ff;padding:11px 18px;font-size:15px}
.chip{border:1px solid rgba(63,208,255,.4);background:transparent;color:#c9efff;border-radius:999px;padding:8px 14px;font-weight:700;cursor:pointer}
.chip.on{background:#3fd0ff;color:#03222f}
.detail b.big{font-size:clamp(24px,3.4vw,34px);display:block;overflow-wrap:anywhere}
.kv{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;padding:10px 0;border-bottom:1px solid rgba(255,255,255,.1)}
.zones{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:14px}
.zcard{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(63,208,255,.25);cursor:pointer;min-width:0}
.zcard.sel{border-color:#3fd0ff;box-shadow:0 0 0 2px rgba(63,208,255,.45)}
.zcard b.score{font-size:42px;display:block;color:#3fd0ff}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.14);margin:10px 0;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#3fd0ff,#7ef0c1)}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:12px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#3fd0ff}
textarea{width:100%;min-height:120px;border-radius:16px;border:1px solid rgba(63,208,255,.3);background:#041824;color:#e8f8ff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#3fd0ff,#7ef0c1);color:#03222f;cursor:pointer;margin-top:12px}
.note{color:#93c6dc;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1067</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="stats" id="stats"></section>
<section class="card"><h2 data-i18n="map"></h2><p class="note" data-i18n="maphint"></p>
<div class="filters"><input type="search" id="q"><span id="linechips"></span><span id="zonechips"></span></div>
<div class="hero"><svg id="map" viewBox="0 0 100 100" role="img"></svg>
<aside class="detail"><h3 data-i18n="detail"></h3><div id="detail"></div></aside></div></section>
<section class="card"><h2 data-i18n="ranking"></h2><div class="zones" id="zones"></div>
<h3 data-i18n="stationlist"></h3><div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Public Transport Atlas",subtitle:"A schematic atlas of transit data and places: lines, stations and zones with coverage, accessibility and daily boardings — private and offline.",map:"Schematic network map",maphint:"Click a station for details, or a zone name or card to filter. Search and line/zone chips filter the map and the list.",detail:"Station detail",ranking:"Coverage ranking by zone",stationlist:"Stations",try:"Map your network",tryhint:"Paste JSON like the example ({\"stations\":[...]}) with schematic x/y from 0 to 100 and analyze locally.",analyze:"Analyze",limits:"Honest limits: a local organizer for transit data you provide, with schematic positions. It does not replace the official transport authority or official GTFS data; always confirm routes, timetables and accessibility with the operator.",stations:"Stations",lines:"Lines",zones:"Zones",boardings:"Boardings/day",accessible:"Accessible",interchanges:"Interchanges",busiest:"Busiest station",coverage:"Coverage",linename:"Line",zonename:"Zone",yes:"yes",no:"no",all:"All",searchph:"Search station, line or zone…",ok:"Atlas updated.",err:"Invalid JSON or station data."},
pt:{title:"Atlas de Transporte Público",subtitle:"Atlas esquemático de dados e lugares de transporte: linhas, estações e zonas com cobertura, acessibilidade e embarques diários — privado e offline.",map:"Mapa esquemático da rede",maphint:"Clique numa estação para detalhes, ou no nome/cartão de uma zona para filtrar. Busca e filtros de linha/zona filtram o mapa e a lista.",detail:"Detalhe da estação",ranking:"Ranking de cobertura por zona",stationlist:"Estações",try:"Mapeie sua rede",tryhint:"Cole JSON como o exemplo ({\"stations\":[...]}) com x/y esquemáticos de 0 a 100 e analise localmente.",analyze:"Analisar",limits:"Limites honestos: organizador local de dados de transporte que você fornece, com posições esquemáticas. Não substitui o órgão oficial de transporte nem dados GTFS oficiais; confirme sempre rotas, horários e acessibilidade com a operadora.",stations:"Estações",lines:"Linhas",zones:"Zonas",boardings:"Embarques/dia",accessible:"Acessíveis",interchanges:"Integrações",busiest:"Estação mais movimentada",coverage:"Cobertura",linename:"Linha",zonename:"Zona",yes:"sim",no:"não",all:"Todas",searchph:"Buscar estação, linha ou zona…",ok:"Atlas atualizado.",err:"JSON ou dados de estação inválidos."},
es:{title:"Atlas de Transporte Público",subtitle:"Atlas esquemático de datos y lugares de transporte: líneas, estaciones y zonas con cobertura, accesibilidad y embarques diarios — privado y sin conexión.",map:"Mapa esquemático de la red",maphint:"Haz clic en una estación para ver detalles, o en el nombre/tarjeta de una zona para filtrar. La búsqueda y los filtros de línea/zona filtran el mapa y la lista.",detail:"Detalle de la estación",ranking:"Ranking de cobertura por zona",stationlist:"Estaciones",try:"Mapea tu red",tryhint:"Pega JSON como el ejemplo ({\"stations\":[...]}) con x/y esquemáticos de 0 a 100 y analiza localmente.",analyze:"Analizar",limits:"Límites honestos: organizador local de datos de transporte que aportas, con posiciones esquemáticas. No sustituye al organismo oficial de transporte ni a los datos GTFS oficiales; confirma siempre rutas, horarios y accesibilidad con la operadora.",stations:"Estaciones",lines:"Líneas",zones:"Zonas",boardings:"Embarques/día",accessible:"Accesibles",interchanges:"Transbordos",busiest:"Estación más concurrida",coverage:"Cobertura",linename:"Línea",zonename:"Zona",yes:"sí",no:"no",all:"Todas",searchph:"Buscar estación, línea o zona…",ok:"Atlas actualizado.",err:"JSON o datos de estación no válidos."}};
let lang=localStorage.getItem("ara1067-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=null,fLine="",fZone="",query="";
const PALETTE=["#3fd0ff","#7ef0c1","#ff7a7a","#c792ff","#ffd166","#6ee7ff"];
function lineColor(name){const i=data.lines.indexOf(name);return PALETTE[(i<0?0:i)%PALETTE.length];}
function visible(s){return (!fLine||s.line===fLine)&&(!fZone||s.zone===fZone)&&(!query||(s.name+" "+s.line+" "+s.zone).toLowerCase().includes(query));}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 document.getElementById("q").placeholder=I18N[lang].searchph;
 if(data)render();}
function render(){const t=I18N[lang];
 if(!sel||!data.stations.some(s=>s.name===sel))sel=data.busiest;
 const cards=[[t.stations,data.station_count],[t.lines,data.line_count],[t.zones,data.zone_count],[t.boardings,data.total_boardings.toLocaleString()],[t.accessible,data.accessible_pct.toFixed(2)+"%"],[t.interchanges,data.interchange_count],[t.busiest,data.busiest]];
 document.getElementById("stats").innerHTML=cards.map(c=>'<div class="stat"><small>'+c[0]+'</small><b>'+c[1]+'</b></div>').join("");
 const chip=(v,cur,kind)=>'<button class="chip'+(cur===v?" on":"")+'" data-'+kind+'="'+v+'">'+(v||t.all)+'</button> ';
 document.getElementById("linechips").innerHTML=chip("",fLine,"fline")+data.lines.map(l=>chip(l,fLine,"fline")).join("");
 const zoneNames=data.zones.map(z=>z.zone);
 document.getElementById("zonechips").innerHTML=chip("",fZone,"fzone")+zoneNames.map(z=>chip(z,fZone,"fzone")).join("");
 document.querySelectorAll("[data-fline]").forEach(b=>b.onclick=()=>{fLine=b.dataset.fline;render();});
 document.querySelectorAll("[data-fzone]").forEach(b=>b.onclick=()=>{fZone=b.dataset.fzone;render();});
 let svg="";
 for(let g=10;g<100;g+=10)svg+='<line x1="'+g+'" y1="0" x2="'+g+'" y2="100" stroke="rgba(63,208,255,.10)" stroke-width=".25"/><line x1="0" y1="'+g+'" x2="100" y2="'+g+'" stroke="rgba(63,208,255,.10)" stroke-width=".25"/>';
 zoneNames.forEach(z=>{const zs=data.stations.filter(s=>s.zone===z);
  const cx=zs.reduce((a,s)=>a+s.x,0)/zs.length,cy=Math.min(...zs.map(s=>s.y))-5;
  svg+='<text class="zone" data-zone="'+z+'" x="'+cx+'" y="'+Math.max(4,cy)+'" font-size="3.6" text-anchor="middle">'+z.toUpperCase()+'</text>';});
 data.lines.forEach(l=>{const pts=data.stations.filter(s=>s.line===l).map(s=>s.x+","+s.y).join(" ");
  svg+='<polyline points="'+pts+'" fill="none" stroke="'+lineColor(l)+'" stroke-width="1.5" stroke-linejoin="round" stroke-linecap="round" opacity="'+((!fLine||fLine===l)?".95":".18")+'"/>';});
 data.stations.forEach(s=>{const r=1.7+Math.sqrt(s.daily_boardings)/55;
  svg+='<g class="'+(visible(s)?"":"dim")+'"><circle class="st'+(s.name===sel?" sel":"")+'" data-st="'+s.name+'" cx="'+s.x+'" cy="'+s.y+'" r="'+r.toFixed(2)+'" fill="'+(s.interchange?"#ffffff":lineColor(s.line))+'"/>'
  +'<text x="'+(s.x+r+.8)+'" y="'+(s.y+1)+'" font-size="3">'+s.name+'</text></g>';});
 document.getElementById("map").innerHTML=svg;
 document.querySelectorAll("[data-st]").forEach(c=>c.onclick=()=>{sel=c.dataset.st;render();});
 document.querySelectorAll("#map [data-zone]").forEach(c=>c.onclick=()=>{fZone=fZone===c.dataset.zone?"":c.dataset.zone;render();});
 const s=data.stations.find(x=>x.name===sel);
 document.getElementById("detail").innerHTML='<b class="big">'+s.name+'</b>'
  +'<div class="kv"><span>'+t.linename+'</span><strong style="color:'+lineColor(s.line)+'">'+s.line+'</strong></div>'
  +'<div class="kv"><span>'+t.zonename+'</span><strong>'+s.zone+'</strong></div>'
  +'<div class="kv"><span>'+t.boardings+'</span><strong>'+s.daily_boardings.toLocaleString()+'</strong></div>'
  +'<div class="kv"><span>'+t.accessible+'</span><strong>'+(s.accessible?t.yes:t.no)+'</strong></div>'
  +'<div class="kv"><span>'+t.interchanges+'</span><strong>'+(s.interchange?t.yes:t.no)+'</strong></div>';
 document.getElementById("zones").innerHTML=data.zones.map(z=>'<div class="zcard'+(fZone===z.zone?" sel":"")+'" data-zcard="'+z.zone+'"><small>'+z.zone.toUpperCase()+' · '+t.coverage+'</small><b class="score">'+z.coverage.toFixed(2)+'</b><div class="bar"><i style="width:'+z.coverage+'%"></i></div><span>'+z.stations+' '+t.stations.toLowerCase()+' · '+z.lines+' '+t.lines.toLowerCase()+' · '+z.boardings.toLocaleString()+' '+t.boardings.toLowerCase()+' · '+z.accessible_pct.toFixed(1)+'% '+t.accessible.toLowerCase()+'</span></div>').join("");
 document.querySelectorAll("[data-zcard]").forEach(c=>c.onclick=()=>{fZone=fZone===c.dataset.zcard?"":c.dataset.zcard;render();});
 document.getElementById("rows").innerHTML=data.stations.filter(visible).slice().sort((a,b)=>b.daily_boardings-a.daily_boardings)
  .map(s=>'<div class="row'+(s.name===sel?" sel":"")+'" data-row="'+s.name+'"><strong>'+s.name+'</strong><span>'+s.line+' · '+s.zone+' · '+s.daily_boardings.toLocaleString()+' '+t.boardings.toLowerCase()+'</span></div>').join("");
 document.querySelectorAll("[data-row]").forEach(c=>c.onclick=()=>{sel=c.dataset.row;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1067-lang",lang);apply();});
document.getElementById("q").oninput=e=>{query=e.target.value.trim().toLowerCase();if(data)render();};
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/atlas",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=null; fLine=""; fZone=""; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({stations:[{name:"Central Hub",line:"Blue",zone:"Center",x:50,y:50,daily_boardings:42000,accessible:true,interchange:true},{name:"Harbor",line:"Green",zone:"South",x:48,y:84,daily_boardings:21000,accessible:true,interchange:false}]},null,2);
apply();
</script></body></html>
"##;
