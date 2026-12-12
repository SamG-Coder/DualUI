// Run from the repository root on Windows after the native and browser builds.
import { mkdirSync, copyFileSync, statSync } from "node:fs";
import { execFileSync } from "node:child_process";

const win = "dist/windows-x64";
mkdirSync(win, {recursive:true});
for (const [source, target] of [
  ["target/release/examples/mail.exe", "Dual UI.exe"],
  ["target/release/examples/viewer.exe", "Dual UI Viewer.exe"],
  ["LICENSE","LICENSE"],
  ["target/release/dualui.dll", "dualui.dll"],
  ["target/release/dualui.dll.lib", "dualui.dll.lib"],
  ["include/dualui.h", "dualui.h"],
  ["examples/host.c", "host.c"],
  ["assets/Inter-LICENSE.txt", "Inter-LICENSE.txt"],
  ["assets/Lucide-LICENSE.txt", "Lucide-LICENSE.txt"]
]) copyFileSync(source, win + "/" + target);

const output = "dist/DualUI.zip";
execFileSync("tar.exe", ["-a", "-c", "-f", output, "README.md", "PERFORMANCE.md", "Cargo.toml",
  "Cargo.lock", "package.json", "package-lock.json", ".gitignore", "assets", "crates", "examples",
  "LICENSE", "CONTRIBUTING.md", "docs", "include", "scripts", "src", "tests", "web", win, "previews"]);
console.log(output, statSync(output).size, "bytes");

