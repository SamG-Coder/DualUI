import { mount, preload } from "./dualui.js";
import { prepare, workflow } from "./workflows.js";

const $ = selector => document.querySelector(selector);
const params = new URLSearchParams(location.search);
const raw = params.get("embed")==="1";
$("header").hidden=raw;
const status = $("output");
let entry;
try {
  if(navigator.gpu) preload().catch(()=>{}); // mount reports startup errors to the page
  // Begin downloading the requested model alongside the catalogue and WASM.
  const id=params.get("example")??"mail";
  const path=id==="mail" || id==="projects"?id+".json":"examples/"+id+".json";
  const model=/^[a-z0-9-]+$/.test(id)?fetch(path).catch(()=>null):null;
  const catalog = await (await fetch("./catalog.json")).json();
  entry = catalog.find(x=>x.id===id);
  if(!entry) throw Error("Unknown example");
  const response=entry.path===path?await model:null;
  const spec = prepare(entry.id,await (response?.ok?response:await fetch(entry.path)).json());
  document.title = entry.title+" · Dual UI";
  for(const x of catalog) $("#example").add(new Option(x.title,x.id));
  $("#example").value=entry.id;
  $("#theme").value=params.get("theme") || spec.theme || "light";
  $("#density").value=params.get("density") || "comfortable";
  $("#source").href=$("#details").href="https://github.com/SamG-Coder/DualUI/blob/main/web/"+entry.path;
  $("#studio").href="studio.html?example="+entry.id;
  $("dialog h2").textContent=entry.title;
  $("dialog p").textContent=entry.guide;
  $("#close").onclick=()=>$("dialog").close();
  $("#help").onclick=()=>$("dialog").showModal();
  $("#reset").onclick=()=>location.reload();
  $("#example").onchange=e=>{
    params.set("example",e.target.value);
    location.search=params.toString();
  };
  const app = window.demo = await mount($("canvas"),spec,{
    haptics:true,
    platform: params.get("platform") ?? "auto",
    preview: params.get("preview") !== "off",
    theme: $("#theme").value || "light",
    density: $("#density").value || "comfortable",
    onEvent: workflow(entry.id,spec)
  });
  function save(name,value) {
    params.set(name,value);
    history.replaceState(null,"","?"+params.toString());
  }
  $("#theme").onchange=e=>{ app.setTheme(e.target.value); save("theme",e.target.value); };
  $("#density").onchange=e=>{ app.setDensity(e.target.value); save("density",e.target.value); };
  status.remove();
} catch(error) {
  const back=document.createElement("a");
  back.href="./"; back.textContent="Back to examples";
  status.textContent="Cannot open the interactive example. "+String(error);
  if(entry) {
    const img=new Image();
    img.src="shots/"+entry.id+".jpg";
    img.alt=entry.title+" preview";
    status.prepend(img);
  }
  status.append(back);
  console.error(error);
}
