// The sparse package for Explorer's right-click menu (packaging/shell/,
// shell/, src-tauri/src/shell_menu.rs): AppxManifest.xml with the app's
// version and the logo, packed with makeappx and signed with the EasyIsland
// certificate (CN=EasyIsland, packaging/shell/easyisland.cer is its public
// part). Signing key:
// - CI: EASYISLAND_SHELL_PFX (base64 of the .pfx) and EASYISLAND_SHELL_PFX_PASSWORD, secrets of the repository;
// - this PC: the certificate in the user's store (Cert:\CurrentUser\My).
// Without one the package stays unsigned and Windows refuses it (shell_menu.rs says so).
// Output in target/<profile>/: easyisland-shell.msix and easyisland.cer.
// Usage: node scripts/shell-pack.mjs [release|prova]

import { readFileSync, writeFileSync, mkdirSync, copyFileSync, existsSync, readdirSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
import { tmpdir } from "node:os";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const profile = process.argv[2] || "release";
const out = join(root, "target", profile);
const stage = join(root, "target", "shell-pkg");

if (process.platform !== "win32") {
  console.log("shell-pack: only on Windows, skipped");
  process.exit(0);
}

const kits = "C:\\Program Files (x86)\\Windows Kits\\10\\bin";
const tool = (name) => {
  if (!existsSync(kits)) return null;
  const versions = readdirSync(kits).filter((d) => /^10\./.test(d)).sort().reverse();
  for (const v of versions) {
    const p = join(kits, v, "x64", name);
    if (existsSync(p)) return p;
  }
  return null;
};
const makeappx = tool("makeappx.exe");
const signtool = tool("signtool.exe");
if (!makeappx || !signtool) {
  console.warn("shell-pack: Windows SDK (makeappx, signtool) not found: no package for the right-click menu");
  process.exit(0);
}

const { version } = JSON.parse(readFileSync(join(root, "src-tauri", "tauri.conf.json"), "utf8"));
rmSync(stage, { recursive: true, force: true });
mkdirSync(stage, { recursive: true });
mkdirSync(out, { recursive: true });
const manifest = readFileSync(join(root, "packaging", "shell", "AppxManifest.xml"), "utf8").replace('Version="VERSION"', `Version="${version}.0"`);
writeFileSync(join(stage, "AppxManifest.xml"), manifest);
copyFileSync(join(root, "src-tauri", "icons", "128x128.png"), join(stage, "logo.png"));

const msix = join(out, "easyisland-shell.msix");
execFileSync(makeappx, ["pack", "/o", "/nv", "/d", stage, "/p", msix], { stdio: ["ignore", "ignore", "inherit"] });
copyFileSync(join(root, "packaging", "shell", "easyisland.cer"), join(out, "easyisland.cer"));

const sign = (args) => execFileSync(signtool, ["sign", "/fd", "SHA256", ...args, msix], { stdio: ["ignore", "ignore", "inherit"] });
const pfx64 = process.env.EASYISLAND_SHELL_PFX;
if (pfx64) {
  const pfx = join(tmpdir(), `easyisland-shell-${process.pid}.pfx`);
  writeFileSync(pfx, Buffer.from(pfx64.trim(), "base64"));
  try {
    // A secret set through a pipe can end with a line break: never part of the password.
    sign(["/f", pfx, "/p", (process.env.EASYISLAND_SHELL_PFX_PASSWORD ?? "").trim()]);
  } finally {
    rmSync(pfx, { force: true });
  }
  console.log(`shell-pack: ${msix} (signed, CI key)`);
} else {
  try {
    sign(["/n", "EasyIsland", "/s", "My"]);
    console.log(`shell-pack: ${msix} (signed, certificate of this PC)`);
  } catch {
    console.warn(`shell-pack: ${msix} NOT signed (no EasyIsland certificate): Windows will refuse it`);
  }
}
