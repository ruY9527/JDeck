import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const allEndpoints = [
  { ecosystem: "npm", source: "official", url: "https://registry.npmjs.org/react" },
  { ecosystem: "npm", source: "npmmirror", url: "https://registry.npmmirror.com/react" },
  { ecosystem: "npm", source: "huawei", url: "https://repo.huaweicloud.com/repository/npm/react" },
  { ecosystem: "npm", source: "tencent", url: "https://mirrors.cloud.tencent.com/npm/react" },
  { ecosystem: "cargo", source: "official", url: "https://index.crates.io/config.json" },
  { ecosystem: "cargo", source: "rsproxy", url: "https://rsproxy.cn/index/config.json" },
];
const endpoints = process.argv.includes('--official-only')
  ? allEndpoints.filter((endpoint) => endpoint.source === 'official')
  : allEndpoints;

const results = await Promise.all(endpoints.map(async (endpoint) => {
  const start = Date.now();
  try {
    const response = await fetch(endpoint.url, { signal: AbortSignal.timeout(8_000) });
    await response.body?.cancel();
    return { ...endpoint, ok: response.ok, status: response.status, elapsed_ms: Date.now() - start };
  } catch (error) {
    return { ...endpoint, ok: false, error: error.cause?.code ?? error.code ?? error.name, elapsed_ms: Date.now() - start };
  }
}));

const directory = fileURLToPath(new URL("../output/verification/", import.meta.url));
await mkdir(directory, { recursive: true });
const proxyEnabled = process.execArgv.includes('--use-env-proxy') || process.env.NODE_USE_ENV_PROXY === '1';
const reportName = proxyEnabled ? 'network-diagnostics-proxy.json' : 'network-diagnostics.json';
await writeFile(`${directory}/${reportName}`, JSON.stringify({ checked_at: new Date().toISOString(), mode: proxyEnabled ? 'environment-proxy' : 'direct', results }, null, 2) + "\n");
for (const result of results) console.log(`${result.ecosystem}/${result.source}: ${result.ok ? "OK" : "FAILED"} (${result.status ?? result.error})`);
if (!["npm", "cargo"].every((ecosystem) => results.some((result) => result.ecosystem === ecosystem && result.ok))) {
  console.error(`No usable source for both npm and Cargo. See output/verification/${reportName}.`);
  process.exitCode = 2;
}
