import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { brotliCompressSync, constants } from "node:zlib";
const run = (tool, ...args) => execFileSync(tool, args, { stdio: "inherit" });
const target = "wasm32-unknown-unknown";
run("cargo", "build", "--locked", "--lib", "--profile", "web", "--target", target);
mkdirSync("web/pkg", { recursive: true });
run("wasm-bindgen", "--target", "web", "--remove-name-section", "--out-dir", "web/pkg",
  "--out-name", "dualui", `target/${target}/web/dualui.wasm`);
// eframe 0.38 forwards touchcancel correctly, but calls preventDefault even on
// non-cancelable events. Guard the DOM binding while retaining the cancel event.
const glue = "web/pkg/dualui.js";
const source = readFileSync(glue, "utf8");
writeFileSync(glue, source.replace("arg0.preventDefault();","if (arg0.cancelable) arg0.preventDefault();"));
for (const asset of ["dualui.js", "dualui_bg.wasm"]) {
  const path = "web/pkg/" + asset;
  const bytes = readFileSync(path);
  const br = brotliCompressSync(bytes, {params:{[constants.BROTLI_PARAM_QUALITY]: 11}});
  writeFileSync(path + ".br", br);
  console.log(asset, bytes.length, "bytes,", br.length, "with Brotli");
}

