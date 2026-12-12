import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { resolve, sep, extname } from "node:path";

const root = fileURLToPath(new URL("../web/", import.meta.url));
const types = { ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".wasm": "application/wasm", ".css": "text/css", ".png":"image/png", ".jpg":"image/jpeg", ".webp":"image/webp", ".svg":"image/svg+xml", ".ttf":"font/ttf" };
export function serve(port = 4173) {
  return createServer(async (req, res) => {
    try {
      const path = decodeURIComponent(new URL(req.url, "http://localhost").pathname);
      const file = resolve(root, "." + (path === "/" ? "/index.html" : path));
      const type = types[extname(file)];
      if (!file.startsWith(resolve(root) + sep) || !type) throw Error();
      const compressed = /\bbr\b/.test(req.headers["accept-encoding"] ?? "") &&
        (file.endsWith("dualui_bg.wasm") || file.endsWith(sep + "pkg" + sep + "dualui.js"));
      const headers = { "Content-Type": type, "Cache-Control": "no-store", Vary: "Accept-Encoding" };
      let data;
      if (compressed) {
        data = await readFile(file + ".br").catch(() => undefined);
        if (data) headers["Content-Encoding"] = "br";
      }
      data ??= await readFile(file);
      res.writeHead(200, headers);
      res.end(data);
    } catch {
      res.writeHead(404).end("Not found");
    }
  }).listen(port, "127.0.0.1");
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const server = serve(Number(process.env.PORT ?? 4173));
  server.on("listening", () => console.log("Dual UI on http://127.0.0.1:" + server.address().port));
}
