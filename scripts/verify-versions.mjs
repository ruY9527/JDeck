import fs from "node:fs";
import path from "node:path";

const root = process.cwd();
const read = (rel) => fs.readFileSync(path.join(root, rel), "utf8");

const pkgVersion = JSON.parse(read("package.json")).version;
const checks = [
  ["Cargo.toml", read("Cargo.toml").match(/^version\s*=\s*"([^"]+)"/m)?.[1]],
  ["src-tauri/tauri.conf.json", JSON.parse(read("src-tauri/tauri.conf.json")).version],
  ["src/App.tsx", read("src/App.tsx").match(/className="badge">v([^<]+)</)?.[1]],
  ["src/pages/Settings.tsx", read("src/pages/Settings.tsx").match(/available\?\.current_version \?\? "([^"]+)"/)?.[1]],
  ["website/src/lib/github.ts", read("website/src/lib/github.ts").match(/FALLBACK_VERSION\s*=\s*"([^"]+)"/)?.[1]],
];

const mismatches = checks.filter(([, version]) => version !== pkgVersion);
if (mismatches.length > 0) {
  console.error(`Version mismatch against package.json (${pkgVersion}):`);
  for (const [file, version] of mismatches) {
    console.error(`  ${file}: ${version ?? "<missing>"}`);
  }
  process.exit(1);
}
console.log(`All ${checks.length + 1} version sources match ${pkgVersion}.`);
