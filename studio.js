import {mount,preload} from "./dualui.js";
const $=q=>document.querySelector(q);
let spec,app,templates=[],history=[],request=0;
function report(text,error=false){
  $("output").textContent=text;
  $("output").classList.toggle("bad",error);
}
const json=x=>JSON.stringify(x,null,2);
function refresh(){
  $("#name").value=spec.name;
  $("#theme").value=spec.theme??"light";
  $("#density").value=spec.density??"comfortable";
  $("#allow").checked=!!spec.reorderable;
  $("#dock").checked=!!spec.workspace;
  $("#dock").disabled=!!spec.grid;
  $("#plot").hidden=!spec.chart;
  $("#chart").value=spec.chart?.kind??"line";
  $("textarea").value=json(spec);
  $("#undo").disabled=!history.length;
  renderOrder();
}
function commit(next,save=true){
  try{
    app.load(next);
    if(save){
      history.push(spec);
      if(history.length>30)history.shift();
    }
    spec=next;
    refresh();
    report(spec.views.length+" views · "+(spec.items?.length??0)+" records");
    return true;
  }catch(e){report(String(e),true);return false}
}
function change(edit){
  if(!app)return;
  const next=structuredClone(spec);
  edit(next);
  if(!commit(next))refresh();
}
function renderOrder(){
  const group=$("#arrange").value,list=spec[group]??[];
  const key=group==="items"?"title":"label";
  const order=$("#order");
  order.replaceChildren();
  if(!list.length) order.textContent="No entries in this template.";
  list.forEach((entry,index)=>{
    const row=document.createElement("div");
    row.className="row";
    const control=(text,name)=>{
      const button=document.createElement("button");
      button.type="button";
      button.textContent=text;
      button.title=name;
      button.setAttribute("aria-label",name+" "+entry[key]);
      row.append(button);
      return button;
    };
    function move(to){
      if(to===index || to<0 || to>=list.length)return;
      change(next=>next[group].splice(to,0,...next[group].splice(index,1)));
      order.children[to]?.querySelector("input").focus({preventScroll:true});
    }
    const grip=control("⠿","Drag to reorder");
    grip.className="grip";
    const input=document.createElement("input");
    input.value=entry[key];
    input.setAttribute("aria-label","Label for "+entry.id);
    input.onchange=()=>change(next=>next[group][index][key]=input.value);
    row.append(input);
    for(const diff of [-1,1]){
      const btn=control(diff<0?"↑":"↓",diff<0?"Move up":"Move down");
      btn.disabled=index+diff<0||index+diff>=list.length;
      btn.onclick=()=>move(index+diff);
    }
    grip.onpointerdown=e=>{
      if(!e.isPrimary || e.button!==0)return;
      grip.setPointerCapture(e.pointerId);
      const start=e.clientY,scroll=$("aside"),top=scroll.scrollTop;
      let to=index;
      row.classList.add("dragging");
      grip.onpointermove=ev=>{
        if(ev.pointerId!==e.pointerId)return;
        const bounds=scroll.getBoundingClientRect();
        if(ev.clientY>bounds.bottom-28)scroll.scrollTop+=12;
        if(ev.clientY<bounds.top+28)scroll.scrollTop-=12;
        const y=ev.clientY-start+scroll.scrollTop-top;
        row.style.transform="translateY("+y+"px)";
        const pitch=row.offsetHeight+6;
        to=Math.max(0,Math.min(list.length-1,index+Math.round(y/pitch)));
        Array.from(order.children).forEach((el,j)=>el.classList.toggle("over",j===to && to!==index));
      };
      const cancel=()=>{
        grip.onpointermove=grip.onpointerup=grip.onpointercancel=grip.onlostpointercapture=null;
        document.removeEventListener("keydown",escape);
        row.style.transform="";
        row.classList.remove("dragging");
        order.querySelector(".over")?.classList.remove("over");
      };
      const escape=ev=>{if(ev.key==="Escape")cancel()};
      document.addEventListener("keydown",escape);
      grip.onpointerup=()=>{cancel();move(to)};
      grip.onpointercancel=grip.onlostpointercapture=cancel;
    };
    order.append(row);
  });
}
async function choose(){
  const serial=++request;
  const entry=templates.find(t=>t.id===$("#template").value);
  try{
    const next=await (await fetch(entry.path)).json();
    if(serial!==request)return;
    if(!app){
      app=await mount($("canvas"),next,{onEvent:event=>{
        $("#event").textContent="Preview · "+event.kind+" "+(event.action??event.view??event.item??event.items?.join(", ")??"");
      }});
      $("#fields").disabled=$("#download").disabled=$("#template").disabled=false;
      spec=next;
      refresh();
      report("Preview ready");
    }else{
      history=[];
      commit(next,false);
    }
  }catch(e){report(String(e),true)}
}
$("#template").onchange=choose;
$("#arrange").onchange=renderOrder;
for(const key of ["name","theme","density"])$("#"+key).onchange=e=>change(x=>x[key]=e.target.value);
$("#allow").onchange=e=>change(x=>x.reorderable=e.target.checked);
$("#dock").onchange=e=>change(x=>x.workspace=e.target.checked);
$("#chart").onchange=e=>change(x=>x.chart.kind=e.target.value);
$("#undo").onclick=()=>{if(history.length)commit(history.pop(),false)};
$("#reset").onclick=()=>{if(spec)commit(spec,false)};
for(const btn of document.querySelectorAll("#platform button"))btn.onclick=()=>{
  if(!app)return;
  for(const b of btn.parentNode.children)b.setAttribute("aria-pressed",b===btn);
  $("#stage").classList.toggle("phone",btn.value!=="auto");
  app.setPlatform(btn.value);
};
for(const btn of [$("#source"),$("#design")])btn.onclick=()=>{
  const source=btn.id==="source";
  $("#code").hidden=!source;
  $("#fields").hidden=source;
  $("#design").setAttribute("aria-pressed",!source);
  $("#source").setAttribute("aria-pressed",source);
};
$("#apply").onclick=()=>{
  try{commit(JSON.parse($("textarea").value))}catch(e){report(String(e),true)}
};
$("#copy").onclick=async()=>{
  try{await navigator.clipboard.writeText($("textarea").value);report("Copied JSON")}
  catch{$("textarea").select();report("Copy the selected text with your keyboard")}
};
$("#download").onclick=()=>{
  if(!$("#code").hidden && $("textarea").value!==json(spec)){
    try{if(!commit(JSON.parse($("textarea").value)))return}catch(e){report(String(e),true);return}
  }
  const a=document.createElement("a");
  a.href=URL.createObjectURL(new Blob([json(spec)],{type:"application/json"}));
  a.download="dualui.json";
  a.click();
  setTimeout(()=>URL.revokeObjectURL(a.href),3000);
};
try{
  preload().catch(()=>{});
  templates=await(await fetch("./catalog.json")).json();
  for(const t of templates)$("#template").add(new Option(t.title,t.id));
  const id=new URLSearchParams(location.search).get("example");
  $("#template").value=templates.some(t=>t.id===id)?id:"mix";
  await choose();
}catch(e){report(String(e),true)}
