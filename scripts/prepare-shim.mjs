import { spawnSync } from "node:child_process";
import { mkdirSync, copyFileSync, chmodSync } from "node:fs";
import { resolve, join } from "node:path";
import { fileURLToPath } from "node:url";
import { verifyLauncher } from "./bundle-utils.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
function run(program, args, capture = false) {
  const result = spawnSync(program, args, { cwd: root, stdio: capture ? "pipe" : "inherit", encoding: "utf8", windowsHide: true });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`${program} ${args.join(" ")} failed (${result.status}): ${result.stderr ?? ""}`);
  return result.stdout;
}
const argument = process.argv.find((value) => value.startsWith("--target="))?.slice(9);
const host = run("rustc", ["-vV"], true).match(/^host: (.+)$/m)?.[1];
const target = argument || process.env.JDECK_BUILD_TARGET || process.env.TAURI_ENV_TARGET_TRIPLE || host;
if (!target || !/^(?:(?:x86_64|aarch64)-pc-windows-msvc|(?:x86_64|aarch64|universal)-apple-darwin)$/.test(target)) throw new Error(`Unsupported desktop target: ${target}`);
const metadata = JSON.parse(run("cargo", ["metadata", "--offline", "--no-deps", "--format-version=1"], true));
const binaries = join(root, "src-tauri", "binaries");
mkdirSync(binaries, { recursive: true });
const output = join(binaries, "jdeck-shim");
const cliOutput = join(binaries, "jdeck-cli");
const platforms = target === "universal-apple-darwin" ? ["aarch64-apple-darwin", "x86_64-apple-darwin"] : [target];
const built = platforms.map((platform) => {
  run("cargo", ["build", "--offline", "--locked", "-p", "jdeck-shim", "-p", "jdeck-cli", "--release", "--target", platform]);
  const suffix = platform.includes("windows") ? ".exe" : "";
  return {
    shim: resolve(metadata.target_directory, platform, "release", `jdeck-shim${suffix}`),
    cli: resolve(metadata.target_directory, platform, "release", `jdeck-cli${suffix}`),
  };
});
for (const kind of ["shim", "cli"]) {
  const destination = kind === "shim" ? output : cliOutput;
  if (built.length === 2) run("lipo", ["-create", ...built.map((item) => item[kind]), "-output", destination]);
  else copyFileSync(built[0][kind], destination);
  if (process.platform !== "win32") chmodSync(destination, 0o755);
  verifyLauncher(destination, target);
  console.log(`Prepared ${target} ${kind}: ${destination}`);
}
