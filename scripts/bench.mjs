import { chromium } from "playwright";
import { once } from "node:events";
import { serve } from "./serve.mjs";
import assert from "node:assert/strict";

const server = serve(0);
await once(server,"listening");
const browser = await chromium.launch({channel:process.env.BROWSER_CHANNEL ?? "msedge"});
try {
  const page = await browser.newPage({ viewport:{width:1440,height:900} });
  page.on("pageerror", error=>console.error(error));
  // Use the real browser input path on a standalone canvas.
  await page.route("**/bench", route => route.fulfill({
    contentType:"text/html",
    body:'<body style="margin:0"><canvas style="width:100vw;height:100vh;display:block"></canvas></body>'
  }));
  await page.goto("http://127.0.0.1:" + server.address().port + "/bench");
  const worksheet=process.argv.includes("--worksheet");
  const result=await page.evaluate(async worksheet=>{
    const {mount}=await import("./dualui.js");
    const spec=await (await fetch(worksheet?"./examples/production.json":"./mail.json")).json();
    const seed=spec.items.slice(0,12);
    spec.items=Array.from({length:100000},(_,i)=>({
      ...seed[i%12], id:String(i), title:seed[i%12].title+" #"+i
    }));
    const frame=()=>new Promise(resolve=>requestAnimationFrame(resolve));
    const canvas=document.querySelector("canvas");
    const start=performance.now();
    window.app=await mount(canvas,spec);
    while(!app.snapshot().frames) await frame();
    return {mountMs:Math.round(performance.now()-start),...app.snapshot()};
  },worksheet);
  console.log("Browser mount (includes WASM loading, JSON and initialisation)",result);
  assert.equal(result.count,100000);
  await page.mouse.move(370,400);
  const report=await page.evaluate(async()=>{
    const canvas=document.querySelector("canvas");
    const frame=()=>new Promise(resolve=>requestAnimationFrame(resolve));
    const intervals=[];
    let last,initial,maxRows=0;
    for(let i=0;i<=270;i++) {
      const now=await frame();
      const s=app.snapshot();
      if(i===30) initial=s.frames;
      if(i>30) intervals.push(now-last);
      maxRows=Math.max(maxRows,s.rowsPainted);
      last=now;
      canvas.dispatchEvent(new WheelEvent("wheel",{bubbles:true,cancelable:true,clientX:370,clientY:400,deltaY:35}));
    }
    intervals.sort((a,b)=>a-b);
    return {callbacks:intervals.length,passes:app.snapshot().frames-initial,maxRows,
      medianMs:+intervals[119].toFixed(2),p95Ms:+intervals[227].toFixed(2)};
  });
  console.log("Scroll animation frame intervals, including browser scheduling",report);
  await page.waitForTimeout(450);
  await page.mouse.click(370,400);
  await page.waitForTimeout(100);
  const selected=await page.evaluate(()=>app.snapshot().selected);
  console.log("Record at the pointer after scrolling",selected);
  assert.ok(Number(selected)>50);
  assert.ok(report.maxRows<(worksheet?22:14) && report.passes>0);
} finally {
  await browser.close();
  server.close();
}

