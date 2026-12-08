// Turns site/src/shots/*.png into lossless WebP and PNG under public/shots/ (lossy codecs smear UI text), and writes
// src/generated/shots.json (logical size per shot) for the HTML template. Safe to re-run any time.
//
// Naming: {main,gamut,traymenu,hdr}-{light,dark}.png, written by scripts/render.ps1. main, gamut and hdr are
// 2x renders of the client area (the site draws the title strip in CSS). traymenu is 1x, like the real menu
// at 100%, and is shown at its natural width (--menu-w in sections.css).
import sharp from "sharp";
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { prismSvg, SMALL_VIEWBOX } from "../src/data/prism.ts";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const src = join(root, "src", "shots");
const out = join(root, "public", "shots");
const gen = join(root, "src", "generated");

const NAMES = ["main", "gamut", "traymenu", "hdr"];
const THEMES = ["light", "dark"];

rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
mkdirSync(gen, { recursive: true });

async function emit(file, base) {
  const img = sharp(file);
  await img.clone().webp({ lossless: true, effort: 6 }).toFile(base + ".webp");
  await img.clone().png({ compressionLevel: 9, palette: false }).toFile(base + ".png");
}

const manifest = {};
for (const n of NAMES) {
  for (const t of THEMES) {
    const key = `${n}-${t}`;
    const main = join(src, `${key}.png`);
    if (!existsSync(main)) {
      console.warn(`missing ${key}.png`);
      continue;
    }
    const m = await sharp(main).metadata();
    const scale = n === "traymenu" ? 1 : 2;
    await emit(main, join(out, key));
    manifest[key] = { pw: m.width, ph: m.height, scale, w: Math.round(m.width / scale), h: Math.round(m.height / scale) };
    console.log(key, `${m.width}x${m.height}`, scale === 2 ? "2x client area" : "1x (tray menu)");
  }
}
writeFileSync(join(gen, "shots.json"), JSON.stringify(manifest, null, 2) + "\n");

// Favicon: the prism in the zoomed small-size composition.
mkdirSync(join(root, "public"), { recursive: true });
writeFileSync(join(root, "public", "favicon.svg"), prismSvg(64, { viewBox: SMALL_VIEWBOX, id: "f" }).replace(' aria-hidden="true" focusable="false"', "") + "\n");
