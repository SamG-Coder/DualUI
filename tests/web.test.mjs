import { test, before, after } from "node:test";
import assert from "node:assert/strict";
import { once } from "node:events";
import { mkdir } from "node:fs/promises";
import { chromium } from "playwright";
import { serve } from "../scripts/serve.mjs";

let server, browser, url;
before(async () => {
  server = serve(0);
  await once(server, "listening");
  url = "http://127.0.0.1:" + server.address().port;
  browser = await chromium.launch({channel:process.env.BROWSER_CHANNEL ?? "msedge"});
  await mkdir("test-results", {recursive:true});
});
after(async () => {
  await browser?.close();
  server?.close();
});

async function start(t, query="", touch=false, userAgent) {
  const page = await browser.newPage({
    viewport: touch ? {width:390,height:844} : {width:1366,height:850},
    hasTouch:touch, isMobile:touch, deviceScaleFactor:touch ? 2 : 1, userAgent
  });
  const errors=[];
  page.on("pageerror", e=>errors.push(e.message));
  page.on("console", msg=> { if(msg.type()==="error") errors.push(msg.text()); });
  t.after(async () => {
    await page.close();
    assert.deepEqual(errors,[]);
  });
  page.setDefaultTimeout(4500);
  await page.goto(url+"/app.html?embed=1&"+query.slice(1));
  await page.waitForFunction(()=>window.demo?.snapshot().frames>=2);
  const snapshot=()=>page.evaluate(()=>demo.snapshot());
  const expect=async (expected) => {
    try {
      await page.waitForFunction(want=>{
        const actual=window.demo.snapshot();
        return Object.keys(want).every(key=>actual[key]===want[key]);
      },expected);
    } catch {
      await page.screenshot({path:"test-results/failure.png"});
      assert.deepEqual(await snapshot(),expected);
    }
    await page.waitForTimeout(90);
  };
  const click=async (x,y) => {
    if (touch) await page.touchscreen.tap(x,y);
    else await page.mouse.click(x,y);
    await page.waitForTimeout(110);
  };
  return {page,click,snapshot,expect};
}

test("desktop WebGPU, idle, presentation, reply, local callback and navigation",async t=>{
  const {page,click,snapshot,expect}=await start(t);
  await expect({platform:"desktop",layout:"ThreePane",count:12,selected:"m1"});
  const adapter=await page.evaluate(async()=> {
    const gpu=await navigator.gpu.requestAdapter();
    return [gpu.info.vendor,gpu.info.architecture];
  });
  t.diagnostic("WebGPU adapter "+adapter.join(" "));
  await page.waitForTimeout(500);
  const initial=await snapshot();
  await page.waitForTimeout(300);
  assert.ok((await snapshot()).frames <= initial.frames+1,"redrew while idle");
  await page.screenshot({path:"test-results/desktop.png"});
  await click(817,554);
  await expect({deck:0});
  await page.keyboard.press("ArrowRight");
  await expect({deck:1});
  await page.keyboard.press("Escape");
  await expect({deck:null});
  await click(693,753);
  await expect({form:"reply"});
  await click(519,475);
  await page.keyboard.type("Ready for Thursday.");
  await click(892,629);
  await expect({form:null});
  await click(81,273);
  await expect({view:"sent",count:2,selected:"local-1"});
  await click(90,195);
  await expect({view:"inbox"});
  await click(320,292);
  await expect({selected:"m2"});
  await click(661,88);
  await expect({count:11,selected:"m3"});
  await click(95,352);
  await expect({view:"archive",count:2,selected:"m2"});
});

test("search, selection, resizing and switching preserve state",async t=>{
  const {page,click,expect}=await start(t);
  await click(485,29);
  await page.keyboard.type("Northwind");
  await expect({count:1,selected:"m2",query:"Northwind"});
  await click(320,186);
  await expect({open:true});
  await page.setViewportSize({width:850,height:800});
  await expect({layout:"Split",query:"Northwind"});
  await page.setViewportSize({width:1366,height:850});
  await expect({layout:"ThreePane"});
  await click(1147,27);
  await expect({platform:"ios",layout:"Stack",open:true,selected:"m2"});
  await click(1249,30);
  await expect({platform:"android",query:"Northwind"});
  await click(1048,31);
  await expect({platform:"desktop",selected:"m2"});
});

for (const platform of ["ios","android"]) {
  test(platform+" touch list, detail, back, create and navigation",async t=>{
    const ios=platform==="ios";
    const {page,click,expect}=await start(t,ios?"?platform=ios":"",true);
    await expect({platform,layout:"Stack",open:false});
    assert.equal(await page.locator("canvas").evaluate(c=>c.width),780);
    await page.screenshot({path:"test-results/"+platform+".png"});
    await click(155,302);
    await expect({open:true,selected:"m2"});
    await click(28,29);
    await expect({open:false});
    await click(350,ios?32:796);
    await expect({form:"compose"});
    await click(69,624);
    await expect({form:null});
    if (ios) {
      await click(144,805);
    } else {
      await click(38,39);
      await click(115,314);
    }
    await expect({view:"starred",count:3});
  });
}

test("landscape phones retain touch navigation in auto mode", async t=>{
  const {page,expect}=await start(t,"",true,"Mozilla/5.0 (iPhone) AppleWebKit Mobile");
  await expect({platform:"ios",layout:"Stack"});
  await page.setViewportSize({width:844,height:390});
  await expect({platform:"ios",layout:"Stack"});
  await page.waitForFunction(()=>document.querySelector("canvas").width===1688);
});

test("a second spec exposes tasks, accepts JS upsert and rejects invalid data",async t=>{
  const {page,click,expect}=await start(t,"?example=projects");
  await expect({view:"active",count:10,selected:"alpha"});
  await page.screenshot({path:"test-results/projects.png"});
  await click(935,89);
  await expect({count:9,selected:"beta"});
  await page.evaluate(()=>demo.upsert({id:"new",bucket:"active",title:"Review"}));
  await expect({count:10});
  await assert.rejects(page.evaluate(()=>demo.upsert({id:"bad",title:"Broken",bucket:"missing"})),/unknown bucket/);
  await expect({count:10});
  await click(797,135);
  await expect({sort:"progress",first:"t7"});
  await click(797,135);
  await expect({reversed:true,first:"new"});
  await page.evaluate(()=>demo.destroy());
});

