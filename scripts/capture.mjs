import { chromium } from "playwright";
import { once } from "node:events";
import { readFile,mkdir } from "node:fs/promises";
import { serve } from "./serve.mjs";
const server=serve(0);
await once(server,"listening");
const base="http://127.0.0.1:"+server.address().port+"/app.html?embed=1&";
const list=JSON.parse(await readFile("web/catalog.json","utf8"));
const browser=await chromium.launch({channel:process.env.BROWSER_CHANNEL??"msedge"});
await mkdir("web/shots",{recursive:true});
try {
  const page=await browser.newPage();
  page.on("pageerror",console.error);
  page.on("console",m=>{if(m.type()==="error")console.error(m.text())});
  const shot=async(id,theme,width,height,file,extra="")=>{
    await page.setViewportSize({width,height});
    await page.goto(base+"example="+id+"&theme="+theme+extra);
    await page.waitForFunction(()=>window.demo?.snapshot().frames>=2,null,{timeout:8000});
    await page.waitForTimeout(350);
    if (id==="editors"||id==="automation"||id==="credential") {
      await page.mouse.click(862,88);
      await page.waitForFunction(()=>window.demo.snapshot().form!==null);
      await page.waitForTimeout(280);
    }
    console.log(file,await page.evaluate(()=>demo.snapshot().rowsPainted));
    await page.screenshot({path:"web/shots/"+file+".jpg",quality:91});
  };
  for(const x of list) await shot(x.id,x.theme,1280,800,x.id,"&preview=off");
  for(const theme of ["light","dark","plum","forest","contrast"]){
    await shot("projects",theme,1366,850,"wide-"+theme,"&preview=off");
    await shot("projects",theme,390,812,"phone-"+theme,"&platform=ios");
  }
}finally{await browser.close();server.close()}
