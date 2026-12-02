import { createHash } from "node:crypto";
import { createReadStream, existsSync, readdirSync, writeFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import { verifyLauncher } from "./bundle-utils.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
const host = spawnSync("rustc", ["-vV"], { encoding: "utf8", windowsHide: true }).stdout?.match(/^host: (.+)$/m)?.[1];
const target = process.argv.find((value) => value.startsWith("--target="))?.slice(9) || process.env.JDECK_BUILD_TARGET || host;
if (!target || !/^(?:(?:x86_64|aarch64)-pc-windows-msvc|(?:x86_64|aarch64|universal)-apple-darwin)$/.test(target)) throw new Error("Provide a supported --target=<triple>");
const debug = process.argv.includes("--debug");
const metadata = spawnSync("cargo", ["metadata", "--offline", "--no-deps", "--format-version=1"], { cwd: root, encoding: "utf8", windowsHide: true });
if (metadata.status !== 0) throw new Error(metadata.error?.message || metadata.stderr);
const targetRoot = JSON.parse(metadata.stdout).target_directory;
const profile = debug ? "debug" : "release";
const directory = resolve(targetRoot, process.argv.includes("--host") ? "" : target, profile);
const source = verifyLauncher(join(root, "src-tauri/binaries/jdeck-shim"), target);
const bundle = join(directory, "bundle");
const resources = target.includes("windows") ? [join(directory, "jdeck-shim")] : readdirSync(join(bundle, "macos"))
  .filter((name) => name.endsWith(".app")).map((name) => join(bundle, "macos", name, "Contents/Resources/jdeck-shim"));
if (resources.length !== 1) throw new Error("Expected exactly one packaged launcher");
for (const resource of resources) {
  if (!verifyLauncher(resource, target).equals(source)) throw new Error(`Packaged launcher differs from prepared resource: ${resource}`);
}
console.log(`Verified ${target} packaged launcher (${source.length} bytes)`);
if (!process.argv.includes("--staged-only")) {
  function walk(path) {
    return readdirSync(path, { withFileTypes: true }).flatMap((entry) => entry.isDirectory() ? walk(join(path, entry.name)) : [join(path, entry.name)]);
  }
  if (!existsSync(bundle)) throw new Error("Installer output directory is missing");
  const installers = walk(bundle).filter((path) => /\.(exe|msi|dmg)$/.test(path)).sort();
  const extensions = target === "x86_64-pc-windows-msvc" ? [".exe", ".msi"] : target.includes("windows") ? [".exe"] : [".dmg"];
  for (const extension of extensions) if (!installers.some((path) => path.endsWith(extension))) throw new Error(`Missing ${extension} installer for ${target}`);
  const lines = [];
  for (const installer of installers) {
    const hash = createHash("sha256");
    for await (const chunk of createReadStream(installer)) hash.update(chunk);
    // Uploads retain each installer's directory relative to bundle/.
    lines.push(`${hash.digest("hex")}  ${relative(bundle, installer).replaceAll("\\", "/")}`);
  }
  const manifest = join(bundle, `SHA256SUMS-${target}.txt`);
  writeFileSync(manifest, lines.join("\n") + "\n");
  console.log(`Verified ${installers.length} installers; checksums: ${manifest}`);
}
