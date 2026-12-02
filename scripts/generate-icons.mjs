// Reproducible native bundle assets, using only Node's standard library.
import { mkdirSync, writeFileSync } from "node:fs";
import { deflateSync } from "node:zlib";
import { fileURLToPath } from "node:url";

const destination = fileURLToPath(new URL("../src-tauri/icons/", import.meta.url));
mkdirSync(destination, { recursive: true });

function crc32(buffer) {
  let crc = 0xffffffff;
  for (const byte of buffer) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) crc = (crc >>> 1) ^ ((crc & 1) ? 0xedb88320 : 0);
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function chunk(type, data) {
  const label = Buffer.from(type);
  const length = Buffer.alloc(4); length.writeUInt32BE(data.length);
  const crc = Buffer.alloc(4); crc.writeUInt32BE(crc32(Buffer.concat([label, data])));
  return Buffer.concat([length, label, data, crc]);
}

function png(size) {
  const pixels = Buffer.alloc(size * (size * 4 + 1));
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const u = x / size, v = y / size;
      const rounded = Math.hypot(Math.max(Math.abs(u - .5) - .28, 0), Math.max(Math.abs(v - .5) - .28, 0)) <= .18;
      // Two offset decks, a small J-shaped cutout, and an indicator dot.
      const back = u > .22 && u < .69 && v > .25 && v < .58;
      const front = u > .31 && u < .78 && v > .41 && v < .74;
      const j = (u > .57 && u < .63 && v > .47 && v < .65) ||
        (u > .43 && u < .63 && v > .61 && v < .67) || (u > .43 && u < .49 && v > .56 && v < .65);
      const dot = Math.hypot(u - .74, v - .27) < .035;
      const color = !rounded ? [0, 0, 0, 0] : j ? [86, 100, 217, 255] : front || dot ? [255, 255, 255, 255] : back ? [166, 176, 255, 255] : [86, 100, 217, 255];
      const offset = y * (size * 4 + 1) + 1 + x * 4;
      color.forEach((value, i) => { pixels[offset + i] = value; });
    }
  }
  const header = Buffer.alloc(13);
  header.writeUInt32BE(size, 0); header.writeUInt32BE(size, 4); header[8] = 8; header[9] = 6;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", header), chunk("IDAT", deflateSync(pixels)), chunk("IEND", Buffer.alloc(0))]);
}

for (const [size, name] of [[32, "32x32.png"], [128, "128x128.png"], [256, "128x128@2x.png"]]) writeFileSync(`${destination}/${name}`, png(size));

const sizes = [32, 128, 256];
const images = sizes.map(png);
const ico = Buffer.alloc(6 + sizes.length * 16);
ico.writeUInt16LE(1, 2); ico.writeUInt16LE(sizes.length, 4);
let offset = ico.length;
sizes.forEach((size, i) => {
  const entry = 6 + i * 16;
  ico[entry] = ico[entry + 1] = size === 256 ? 0 : size;
  ico.writeUInt16LE(1, entry + 4); ico.writeUInt16LE(32, entry + 6);
  ico.writeUInt32LE(images[i].length, entry + 8); ico.writeUInt32LE(offset, entry + 12);
  offset += images[i].length;
});
writeFileSync(`${destination}/icon.ico`, Buffer.concat([ico, ...images]));

const icnsEntries = [[128, "ic07"], [256, "ic08"], [512, "ic09"]].map(([size, type]) => {
  const data = png(size), header = Buffer.alloc(8);
  header.write(type); header.writeUInt32BE(data.length + 8, 4);
  return Buffer.concat([header, data]);
});
const icns = Buffer.alloc(8); icns.write("icns"); icns.writeUInt32BE(8 + icnsEntries.reduce((sum, entry) => sum + entry.length, 0), 4);
writeFileSync(`${destination}/icon.icns`, Buffer.concat([icns, ...icnsEntries]));
console.log("Generated JDeck PNG, ICO and ICNS bundle icons.");
