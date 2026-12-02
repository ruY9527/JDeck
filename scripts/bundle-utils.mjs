import { readFileSync, statSync } from "node:fs";

const machines = new Map([[0x8664, "x86_64"], [0xaa64, "aarch64"], [0x01000007, "x86_64"], [0x0100000c, "aarch64"]]);

export function binaryArchitectures(bytes) {
  if (bytes.length >= 64 && bytes.toString("ascii", 0, 2) === "MZ") {
    const offset = bytes.readUInt32LE(0x3c);
    if (offset + 6 > bytes.length || bytes.toString("ascii", offset, offset + 4) !== "PE\0\0") throw new Error("Invalid PE header");
    const arch = machines.get(bytes.readUInt16LE(offset + 4));
    if (!arch) throw new Error("Unsupported PE architecture");
    return [arch];
  }
  if (bytes.length < 8) throw new Error("Truncated native launcher");
  const magic = bytes.readUInt32BE(0);
  if ([0xfeedfacf, 0xcffaedfe].includes(magic)) {
    const arch = machines.get(magic === 0xcffaedfe ? bytes.readUInt32LE(4) : bytes.readUInt32BE(4));
    if (!arch) throw new Error("Unsupported Mach-O architecture");
    return [arch];
  }
  if ([0xcafebabe, 0xcafebabf].includes(magic)) {
    const count = bytes.readUInt32BE(4);
    const stride = magic === 0xcafebabf ? 32 : 20;
    if (count < 1 || count > 8 || 8 + count * stride > bytes.length) throw new Error("Invalid universal Mach-O header");
    const arches = [];
    for (let index = 0; index < count; index++) {
      const offset = 8 + index * stride;
      const arch = machines.get(bytes.readUInt32BE(offset));
      if (!arch) throw new Error("Unsupported universal Mach-O architecture");
      arches.push(arch);
    }
    return arches.sort();
  }
  throw new Error("Launcher is not a supported PE / Mach-O executable");
}

export function verifyLauncher(path, target) {
  const bytes = readFileSync(path);
  const windows = target.endsWith("pc-windows-msvc");
  if (windows !== (bytes.toString("ascii", 0, 2) === "MZ")) throw new Error(`Launcher OS does not match ${target}: ${path}`);
  const expected = target.startsWith("universal-") ? ["aarch64", "x86_64"] : [target.split("-")[0]];
  const actual = binaryArchitectures(bytes).sort();
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`Expected ${expected}, found ${actual}: ${path}`);
  if (!windows && !(statSync(path).mode & 0o111)) throw new Error(`Launcher is not executable: ${path}`);
  return bytes;
}
