import { chromium } from "playwright";
import { once } from "node:events";
import { serve } from "./serve.mjs";

const server = serve(0);
await once(server,"listening");
const browser = await chromium.launch({channel:process.env.BROWSER_CHANNEL ?? "msedge"});
try {
  const url = process.argv[2] ?? "http://127.0.0.1:"+server.address().port+"/";
  const times = [];
  for(let i=0;i<7;i++) {
    const page = await browser.newPage({viewport:{width:1440,height:900}});
    await page.goto(new URL("app.html?example=mail&embed=1",url).href);
    const sample = await page.evaluate(async()=>{
      while(!window.demo?.snapshot().frames) {
        if(performance.now()>20000) throw Error("No first frame");
        await new Promise(requestAnimationFrame);
      }
      const wasm=performance.getEntriesByType("resource").find(r=>r.name.endsWith(".wasm"));
      return {ms:Math.round(performance.now()),encodedBytes:wasm?.encodedBodySize};
    });
    times.push(sample.ms);
    console.log(sample);
    await page.close();
  }
  console.log("Median navigation to first observed render pass in a fresh context",times.sort((a,b)=>a-b)[3],"ms");
} finally {
  await browser.close();
  server.close();
}
