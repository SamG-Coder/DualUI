const $=q=>document.querySelector(q);
const params=new URLSearchParams(location.search);
if(params.has("example")||params.has("platform")) location.replace("app.html?"+params);
const themes={light:"#225fe9",dark:"#253153",forest:"#007964",plum:"#7e3eb1",contrast:"#111"};
let theme=Object.hasOwn(themes,params.get("theme")) ? params.get("theme") : "light";
let explicit=params.has("theme");
let area=params.get("area")||"";
let examples=[];

function setTheme(name) {
  theme=name;
  for(const id of ["wide","phone"]) $("#"+id).src="shots/"+id+"-"+name+".jpg";
  $("#themeName").textContent=name==="contrast"?"High contrast":name[0].toUpperCase()+name.slice(1);
  for(const swatch of document.querySelectorAll("#swatches button"))
    swatch.setAttribute("aria-pressed",swatch.dataset.name===name);
  $("#launch").href="app.html?example=projects&theme="+name;
}
for(const [name,color] of Object.entries(themes)) {
  const b=document.createElement("button");
  b.title=name==="contrast"?"High contrast":name[0].toUpperCase()+name.slice(1);
  b.setAttribute("aria-label",b.title);
  b.style.setProperty("--swatch",color);
  b.dataset.name=name;
  b.onclick=()=>{ explicit=true;setTheme(name);render(); };
  $("#swatches").insertBefore(b,$("#themeName"));
}
setTheme(theme);

function render() {
  const query=$("#search").value.trim().toLowerCase(),type=$("#pattern").value;
  const filtered=examples.filter(x=>(!area||area===x.category) && (!type||type===x.pattern) &&
    [x.title,x.category,x.pattern,x.challenge,x.guide].join(" ").toLowerCase().includes(query));
  for(const el of document.querySelectorAll("#filters button"))el.setAttribute("aria-pressed",area===el.value);
  $("#count").textContent=filtered.length;
  $("#empty").hidden=filtered.length>0;
  const fragment=document.createDocumentFragment();
  for (const x of filtered) {
    const dom=$("#card").content.cloneNode(true);
    const find=selector=>dom.querySelector(selector);
    find(".open").href=find(".run").href="app.html?example="+x.id+"&theme="+(explicit?theme:x.theme);
    find("h3").textContent=x.title;
    find("p").textContent=x.challenge;
    find(".meta").textContent=x.category+"  /  "+x.pattern;
    find("img").src="shots/"+x.id+".jpg";
    find(".spec").href="https://github.com/SamG-Coder/DualUI/blob/main/web/"+x.path;
    find(".run").setAttribute("aria-label","Open "+x.title);
    find(".spec").setAttribute("aria-label",x.title+" source");
    fragment.append(dom);
  }
  $("#grid").replaceChildren(fragment);
  const state=new URLSearchParams();
  for(const [key,value] of Object.entries({area,pattern:type,q:query,theme:explicit?theme:""}))if(value)state.set(key,value);
  history.replaceState(null,"",location.pathname+(state.size?"?"+state:"")+location.hash);
}
try {
  examples=await (await fetch("catalog.json")).json();
  const featured=["mix","pipeline","planner","workbook","editors","workspace","comparison","production","worker","forecast","traffic","automation","credential","projects","expenses"];
  const rank=x=>featured.includes(x.id)?featured.indexOf(x.id):featured.length;
  examples.sort((a,b)=>rank(a)-rank(b));
  for(const type of new Set(examples.map(x=>x.pattern)))$("#pattern").add(new Option(type,type));
  for(const label of ["",...new Set(examples.map(x=>x.category))]){
    const btn=document.createElement("button");
    btn.value=label;btn.textContent=label||"All";
    btn.onclick=()=>{area=label;render();};
    $("#filters").append(btn);
  }
  $("#search").value=params.get("q")||"";
  $("#pattern").value=params.get("pattern")||"";
  $("#search").oninput=$("#pattern").onchange=render;
  $("#clear").onclick=()=>{area="";$("#search").value="";$("#pattern").value="";render();};
  render();
} catch(e) {
  $("#grid").textContent="Could not load the example catalogue. Reload to try again.";
  console.error(e);
}
