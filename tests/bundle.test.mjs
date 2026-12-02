import { test } from "node:test";
import assert from "node:assert/strict";
import { binaryArchitectures } from "../scripts/bundle-utils.mjs";

test("PE launcher architecture is read from the executable", () => {
  const bytes = Buffer.alloc(128); bytes.write("MZ"); bytes.writeUInt32LE(64, 60); bytes.write("PE\0\0", 64);
  bytes.writeUInt16LE(0x8664, 68); assert.deepEqual(binaryArchitectures(bytes), ["x86_64"]);
  bytes.writeUInt16LE(0xaa64, 68); assert.deepEqual(binaryArchitectures(bytes), ["aarch64"]);
  bytes.writeUInt32LE(1000, 60); assert.throws(() => binaryArchitectures(bytes), /Invalid PE/);
});
test("Mach-O launchers distinguish Intel, Apple Silicon and universal", () => {
  const thin = Buffer.alloc(32); thin.writeUInt32LE(0xfeedfacf); thin.writeUInt32LE(0x01000007, 4);
  assert.deepEqual(binaryArchitectures(thin), ["x86_64"]);
  thin.writeUInt32LE(0x0100000c, 4); assert.deepEqual(binaryArchitectures(thin), ["aarch64"]);
  const fat = Buffer.alloc(48); fat.writeUInt32BE(0xcafebabe); fat.writeUInt32BE(2, 4);
  fat.writeUInt32BE(0x01000007, 8); fat.writeUInt32BE(0x0100000c, 28);
  assert.deepEqual(binaryArchitectures(fat), ["aarch64", "x86_64"]);
  fat.writeUInt32BE(3, 4); assert.throws(() => binaryArchitectures(fat), /Invalid universal/);
  assert.throws(() => binaryArchitectures(Buffer.from("bad")), /Truncated/);
});
