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
  url = process.env.DUALUI_TEST_URL?.replace(/\/$/,"") ?? "http://127.0.0.1:" + server.address().port;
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
  page.setDefaultTimeout(process.env.DUALUI_TEST_URL?15000:4500);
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


async function drag(page,x,y,endX,endY) {
  await page.mouse.move(x,y);
  await page.mouse.down();
  await page.mouse.move(endX,endY,{steps:20});
  await page.waitForTimeout(80);
  await page.mouse.up();
  await page.waitForTimeout(240);
}

test("dragging a card respects allowed transitions",async t=>{
  const {page}=await start(t,"?example=pipeline&preview=off");
  const bucket=()=>page.evaluate(()=>demo.item("pipeline-1").bucket);
  await drag(page,337,226,827,250);
  assert.equal(await bucket(),"a");
  await drag(page,337,226,585,250);
  assert.equal(await bucket(),"b");
});

test("worksheet paste, undo, edit, context menu, resize, reorder and range selection",async t=>{
  const {page,click,expect,snapshot}=await start(t,"?example=production&preview=off");
  await page.context().grantPermissions(["clipboard-read","clipboard-write"],{origin:new URL(url).origin});
  const write=text=>page.evaluate(s=>navigator.clipboard.writeText(s),text);
  const units=()=>page.evaluate(()=>demo.item("production-1").values.units.number);
  await click(545,216);
  await write("101\t20\n99\t11");
  await page.keyboard.press("Control+v");
  await page.waitForFunction(()=>demo.item("production-2").values.hours.number===11);
  assert.equal(await units(),101);
  await page.keyboard.press("Control+z");
  await page.waitForFunction(()=>demo.item("production-1").values.units.number===12);
  await write("723");
  await page.mouse.click(554,216,{button:"right"});
  await page.waitForTimeout(200);
  await click(620,335);
  await page.waitForFunction(()=>demo.item("production-1").values.units.number===723);
  await page.waitForTimeout(350);
  await page.mouse.dblclick(548,216,{delay:60});
  await page.waitForTimeout(180);
  await page.keyboard.press("Control+a");
  await page.keyboard.type("534",{delay:25});
  await page.keyboard.press("Enter");
  await page.waitForFunction(()=>demo.item("production-1").values.units.number===534);
  await drag(page,614,179,668,179);
  assert.ok((await snapshot()).columnWidths.units>169);
  await drag(page,541,179,754,179);
  assert.deepEqual((await snapshot()).columns.slice(0,2),["hours","units"]);
  await click(250,219);
  await page.keyboard.down("Shift");await click(250,351);await page.keyboard.up("Shift");
  await expect({checked:4});
  await click(280,132);
  const text=await page.evaluate(()=>navigator.clipboard.readText());
  assert.equal(text.trim().split(/\r?\n/).length,4);
  assert.match(text,/^Pump housing · 180\t2\t534\t/);
});

test("charts share selection, support reduced motion and stop redrawing",async t=>{
  const {page,click,snapshot,expect}=await start(t,"?example=forecast&preview=off");
  await click(520,261);
  await expect({selected:"forecast-3",chart:"bar"});
  await click(1254,145);
  await expect({chart:"line"});
  await click(277,145);
  await expect({metric:"budget"});
  await click(1326,145);
  await expect({chart:"donut"});
  await page.emulateMedia({reducedMotion:"reduce"});
  await expect({reducedMotion:true});
  await page.mouse.move(5,5);
  await page.waitForTimeout(600);
  const initial=(await snapshot()).frames;
  await page.waitForTimeout(300);
  assert.ok((await snapshot()).frames<=initial+1);
});

test("preference form commits controls, rejects invalid dates, and preserves changes",async t=>{
  const {page,click,expect}=await start(t,"?example=automation&preview=off");
  await click(923,89);await expect({form:"configure"});
  await click(434,195);await drag(page,719,266,567,266);
  await click(607,411);await click(568,482);await click(898,341);await click(461,412);
  await click(507,549);await page.keyboard.press("Control+a");await page.keyboard.type("2027-02-29");
  await click(899,725);await expect({form:"configure"});
  await click(507,549);await page.keyboard.press("Control+a");await page.keyboard.type("2028-02-29");
  await click(899,725);await expect({form:null});
  const before=await page.evaluate(()=>demo.item("automation-1").values);
  assert.equal(before.channel,"Inbox");
  assert.equal(before.limit.number,4);
  assert.equal(before.enabled,"false");
  assert.equal(before.mode,"Weekly");
  assert.ok(before.threshold.percent<40);
  await click(923,89);await expect({form:"configure"});await click(899,725);await expect({form:null});
  assert.deepEqual(await page.evaluate(()=>demo.item("automation-1").values),before);
});

test("password input requires acknowledgement and never enters the record or snapshot",async t=>{
  const {page,click,expect}=await start(t,"?example=credential&preview=off");
  await click(923,89);await expect({form:"credential"});
  await click(500,382);await page.keyboard.type("fictional-sample");
  await click(894,540);await expect({form:"credential"});
  const exposed=()=>page.evaluate(()=>JSON.stringify([demo.snapshot(),demo.rows()]).includes("fictional-sample"));
  assert.equal(await exposed(),false);
  await click(430,456);await click(894,540);await expect({form:null});
  assert.equal(await exposed(),false);
});


async function fingers(page) {
  const device=await page.context().newCDPSession(page);
  const touch=async(type,x=0,y=0)=>device.send("Input.dispatchTouchEvent",{
    type:"touch"+type, touchPoints:["End","Cancel"].includes(type)?[]:[{x,y,id:1}]
  });
  const move=async(x,y,a,b)=>{
    await touch("Start",x,y);
    await page.waitForTimeout(60);
    for(let n=1;n<=14;n++){
      await touch("Move",x+(a-x)*n/14,y+(b-y)*n/14);
      await page.waitForTimeout(12);
    }
    await page.waitForTimeout(120);
  };
  return {touch,move};
}

test("touch drag carries a stable card and cancels without committing",async t=>{
  const {page,expect,snapshot}=await start(t,"?example=pipeline&preview=off&platform=android",true);
  const {touch,move}=await fingers(page);
  await move(370,207,170,420);
  const {drag}=await snapshot();
  assert.equal(drag.id,"pipeline-1");
  assert.ok(drag.allowed);
  await touch("Cancel");
  await expect({drag:null});
  const stage=()=>page.evaluate(()=>demo.item("pipeline-1").bucket);
  assert.equal(await stage(),"a");
  await move(370,207,170,420);
  await touch("End");
  await page.waitForFunction(()=>demo.item("pipeline-1").bucket==="b");
  assert.equal(await stage(),"b");
});

test("scrub the donut on touch, then lift a segment as a record",async t=>{
  const {page,expect,snapshot}=await start(t,"?example=mix&platform=android&preview=off",true);
  await page.waitForTimeout(400);
  const {touch}=await fingers(page);
  await touch("Start",151,260);
  await expect({inspecting:"mix-1"});
  assert.match((await snapshot()).tooltip,/Cloud.+68,000.+32\.8%/);
  await touch("Move",51,276);
  await page.waitForFunction(()=>demo.snapshot().inspecting && demo.snapshot().inspecting!=="mix-1");
  await touch("Move",90,520);
  await page.waitForFunction(()=>demo.snapshot().drag?.id==="mix-1");
  await touch("Cancel");
  await expect({drag:null});
});

test("iOS chart touch, grip tools and the phone worksheet",async t=>{
  const {page,snapshot,expect,click}=await start(t,"?example=traffic&platform=ios&preview=off",true);
  const {touch,move}=await fingers(page);
  await page.waitForTimeout(380);
  await move(82,266,240,266);
  assert.equal((await snapshot()).inspecting,"traffic-8");
  assert.ok((await snapshot()).tooltip);
  await touch("End");
  await page.goto(url+"/app.html?embed=1&example=production&platform=android&preview=off");
  await page.waitForFunction(()=>window.demo?.snapshot().frames>=2);
  await click(313,96);
  await expect({table:true});
  await click(181,221);
  await move(185,220,308,310);
  await touch("End");
  await page.waitForTimeout(160);
  assert.deepEqual((await snapshot()).cellRange,[0,0,2,1]);
  await click(116,225);
  await expect({actions:true});
});

test("desktop tooltip, moving the plotted record and keyboard reorder",async t=>{
  const {page,expect,snapshot}=await start(t,"?example=mix&preview=off");
  await page.waitForTimeout(350);
  await page.mouse.move(456,235);
  await expect({inspecting:"mix-1"});
  assert.match((await snapshot()).tooltip,/Cloud.+68,000.+32\.8%/);
  await drag(page,456,235,408,549);
  await expect({first:"mix-2"});
  await page.keyboard.press("Alt+ArrowUp");
  await expect({first:"mix-1"});
  await page.keyboard.press("Shift+F10");
  await expect({actions:true});
});

test("rectangular copy, fill down, and column filters",async t=>{
  const {page,click,snapshot}=await start(t,"?example=production&preview=off");
  await page.context().grantPermissions(["clipboard-read","clipboard-write"],{origin:new URL(url).origin});
  await drag(page,546,216,696,301);
  assert.deepEqual((await snapshot()).cellRange,[0,0,2,1]);
  await page.keyboard.press("Control+c");
  await page.waitForTimeout(150);
  const text=await page.evaluate(()=>navigator.clipboard.readText());
  assert.equal(text.replaceAll("\r",""),"12\t2\n25\t3\n38\t4");
  await click(548,216);
  await page.waitForTimeout(330);
  await drag(page,609,236,606,388);
  assert.deepEqual(await page.evaluate(()=>demo.rows().slice(0,5).map(x=>x.values.units.number)),[12,12,12,12,12]);
  await page.mouse.click(546,179,{button:"right"});
  await page.waitForTimeout(220);
  await click(607,351);
  await page.keyboard.type(">=70");
  await click(602,382);
  await page.waitForFunction(()=>demo.snapshot().filters.units===">=70");
  assert.ok(await page.evaluate(()=>demo.rows().length>0 && demo.rows().every(x=>x.values.units.number>=70)));
});

test("schedule bars move and resize, undo restores, week moves the same item",async t=>{
  const {page,click,expect}=await start(t,"?example=planner&preview=off");
  const task=()=>page.evaluate(()=>demo.item("task-0").values);
  await drag(page,529,232,808,232);
  assert.equal((await task()).date,"2026-07-08");
  await page.keyboard.press("Control+z");
  await page.waitForFunction(()=>demo.item("task-0").values.date==="2026-07-06");
  await drag(page,726,232,1021,232);
  assert.equal((await task()).duration.number,5);
  await click(441,139);
  await expect({schedule:2});
  await drag(page,291,223,620,225);
  assert.equal((await task()).date,"2026-07-08");
  await click(521,139);
  await expect({schedule:3});
  await click(607,139);
  await expect({schedule:4});
});

test("document tabs and dock positions preserve the active record",async t=>{
  const {click,snapshot,expect}=await start(t,"?example=workspace&preview=off");
  await click(352,315);
  await expect({selected:"doc-1"});
  assert.deepEqual((await snapshot()).tabs,["doc-0","doc-1"]);
  await click(1292,82);await expect({dock:1});
  await click(1336,82);await expect({dock:2,selected:"doc-1"});
  await click(273,82);await expect({selected:"doc-0"});
  await click(1249,82);await expect({dock:0});
});

test("calendar, time, suggestions, formatted fields and masked input",async t=>{
  const {page,click,expect}=await start(t,"?example=editors&preview=off");
  await click(923,88);await expect({form:"event"});
  await click(917,235);await click(985,407);
  await click(917,307);await click(1007,438);await click(921,560);
  await click(519,383);await page.keyboard.press("Control+a");await page.keyboard.type("Studio");
  await page.waitForTimeout(230);
  await click(531,455);
  await click(512,525);await page.keyboard.press("Control+a");await page.keyboard.type("324765",{delay:20});
  await click(880,687);await expect({form:null});
  const row=await page.evaluate(()=>demo.item("brief-0"));
  assert.deepEqual([row.values.date,row.values.time,row.values.venue,row.values.code],["2026-07-15","14:30","Studio West","324-765"]);
});

test("live updates, extra plot types and zoom",async t=>{
  const {page,click,expect,snapshot}=await start(t,"?example=comparison&preview=off");
  await click(935,85);
  await page.waitForFunction(()=>demo.item("sample-0").values.north.number!==190);
  await click(935,85);
  await click(726,144);await click(788,217);await expect({chart:"stacked"});
  await click(726,144);await click(787,249);await expect({chart:"scatter"});
  await click(726,144);await click(760,290);
  assert.ok((await snapshot()).chartZoom>0);
});

test("worker paging and workbook export",async t=>{
  const {page,click,expect}=await start(t,"?example=worker&preview=off");
  await expect({count:100,first:"account-0"});
  assert.equal(await page.evaluate(()=>demo.rows().at(-1).id),"account-99");
  await click(1035,86);await expect({count:100,first:"account-100"});
  await page.goto(url+"/app.html?embed=1&example=workbook&preview=off");
  await page.waitForFunction(()=>window.demo?.snapshot().frames>=2);
  const download=page.waitForEvent("download");
  await click(110,113);
  assert.equal((await download).suggestedFilename(),"pricing.xlsx");
});

test("studio applies drag edits, supports undo and keeps invalid JSON out of the preview",async t=>{
  const p=await browser.newPage({viewport:{width:1366,height:850},hasTouch:true});
  t.after(()=>p.close());
  await p.goto(url+"/studio.html");
  await p.waitForSelector("#template:enabled",{timeout:14000});
  await p.selectOption("#arrange","items");
  const first=async()=>JSON.parse(await p.locator("textarea").inputValue()).items[0].title;
  assert.equal(await first(),"Cloud");
  const r=await p.locator(".grip").first().boundingBox();
  const {touch,move}=await fingers(p);
  await move(r.x+13,r.y+15,r.x+13,r.y+100);
  await touch("End");
  await p.waitForTimeout(180);
  assert.equal(await first(),"Design");
  await p.click("#undo");
  assert.equal(await first(),"Cloud");
  await p.click("#source");
  await p.fill("textarea",'{"name":"Invalid","views":[]}');
  await p.click("#apply");
  assert.match(await p.locator("output").textContent(),/view/);
  await p.click("#reset");assert.equal(await first(),"Cloud");
});

test("application-defined drop targets open a form for the dragged record",async t=>{
  const {page,expect}=await start(t,"?example=editors&preview=off");
  await drag(page,336,264,480,804);
  await expect({form:"event",selected:"brief-1"});
});

test("phone long-press help, moving an assignment and swipe actions",async t=>{
  const {page,expect,snapshot}=await start(t,"?example=planner&platform=android&preview=off",true);
  const {touch,move}=await fingers(page);
  await touch("Start",132,284);
  await page.waitForFunction(()=>demo.snapshot().tooltip?.includes("Design review"));
  assert.match((await snapshot()).tooltip,/Jordan Lee/);
  await touch("Cancel");
  await page.waitForTimeout(180);
  await move(130,284,218,285);
  assert.equal((await snapshot()).drag?.kind,"appointment");
  await touch("End");
  await page.waitForFunction(()=>demo.item("task-0").values.date==="2026-07-08");
  await page.goto(url+"/app.html?embed=1&example=mail&platform=android&preview=off");
  await page.waitForFunction(()=>window.demo?.snapshot().frames>=2);
  await move(218,226,80,224);
  await touch("End");
  await expect({actions:true});
});
