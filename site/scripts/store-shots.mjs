// Renders the Microsoft Store screenshots: docs/store/store-<n>-<name>.png (1920x1080), one set.
// Each one is real app UI from `Spectrum.exe --render` (showcase data, off-screen, changes nothing), composed on a
// soft background with Windows 11 style shadows and captured with headless Edge. The gap above the caption, the
// gap between caption and screenshot and the gap below the screenshot are equal: measured on the caption's ink,
// so they look equal too. Captions match the "Screenshots" section of packaging/store-listing.md.
// Run: npm run store-shots [-- --exe <path to Spectrum.exe>]
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import sharp from "sharp";
import { prismSvg, SMALL_VIEWBOX } from "../src/data/prism.ts";
import { FONT_CSS, repoRoot, screenshot } from "./lib.mjs";

const W = 1920;
const H = 1080;
/** Height every screenshot is scaled to; the three gaps share what is left beside the caption. */
const IMG_H = 882;
const CAPTION_PX = 60;

const arg = (name) => {
  const i = process.argv.indexOf(name);
  return i > 0 ? process.argv[i + 1] : undefined;
};
const srcExe = arg("--exe") ?? join(repoRoot, "target", "release", "Spectrum.exe");
if (!existsSync(srcExe)) throw new Error(`missing ${srcExe}: run cargo build --release first`);

// A private copy, so a rebuild of target\ during the run can't lock or swap the exe.
const work = mkdtempSync(join(tmpdir(), "spectrum-store-"));
const exe = join(work, "Spectrum.exe");
copyFileSync(srcExe, exe);

const outDir = join(repoRoot, "docs", "store");
mkdirSync(outDir, { recursive: true });

/**
 * The surface at `scale` (1 = 100%), as a file URL and its size in pixels, shown 1:1 in the page.
 * Below 200% it's rendered at 200% and downscaled with Lanczos, so text keeps the 200% shapes.
 */
async function render(surface, theme, scale, framed, padBottom = 0) {
  const at = Math.max(scale, 2);
  const raw = join(work, `${surface}-${theme}-${at}${framed ? "-f" : ""}.png`);
  const args = ["--render", surface, "--theme", theme, "--scale", String(at), ...(framed ? ["--frame"] : []), "--out", raw];
  const r = spawnSync(exe, args, { stdio: "ignore", timeout: 60000 });
  if (r.error) throw r.error;
  if (r.status !== 0 || !existsSync(raw)) throw new Error(`render ${surface} ${theme} failed (${r.status})`);
  let out = raw;
  if (at !== scale) {
    const m = await sharp(raw).metadata();
    out = raw.replace(/\.png$/, `-${scale}.png`);
    await sharp(raw).resize(Math.round((m.width * scale) / at), Math.round((m.height * scale) / at), { kernel: "lanczos3" }).png().toFile(out);
  }
  if (padBottom) {
    const { data, info } = await sharp(out).raw().toBuffer({ resolveWithObject: true });
    const i = ((info.height - 1) * info.width + 2) * info.channels;
    const padded = out.replace(/\.png$/, "-pad.png");
    await sharp(out).extend({ bottom: padBottom, background: { r: data[i], g: data[i + 1], b: data[i + 2], alpha: 1 } }).png().toFile(padded);
    out = padded;
  }
  const { width, height } = await sharp(out).metadata();
  return { src: pathToFileURL(out).href, w: width, h: height };
}

/** Height of a surface at 100%. */
async function height1x(surface, framed) {
  return (await render(surface, "light", 1, framed)).h;
}

const lightShadows = {
  ink: "#161412",
  // Windows 11 DWM-like: a tight contact shadow and a wide soft one.
  win: "0 0 0 1px rgba(0,0,0,.02), 0 2px 6px rgba(40,30,20,.10), 0 18px 48px rgba(40,30,20,.16), 0 40px 90px rgba(40,30,20,.10)",
  menu: "0 2px 4px rgba(40,30,20,.08), 0 10px 28px rgba(40,30,20,.16)",
  desk: "linear-gradient(160deg, #F7F5F1 0%, #EFEBE4 100%)",
  bar: "rgba(238,236,232,.96)",
  barLine: "#DCD7CE",
  barDim: "#5E5850",
  hover: "rgba(0,0,0,.06)",
};
const darkShadows = {
  ink: "#ECE7DF",
  win: "0 0 0 1px rgba(0,0,0,.35), 0 2px 8px rgba(0,0,0,.40), 0 18px 48px rgba(0,0,0,.50), 0 40px 90px rgba(0,0,0,.35)",
  menu: "0 2px 4px rgba(0,0,0,.30), 0 10px 28px rgba(0,0,0,.50)",
};
const themes = {
  light: { ...lightShadows, bg: "radial-gradient(1400px 900px at 50% 38%, #FBFAF7 0%, #F4F1EB 55%, #ECE7DE 100%)" },
  // A step darker than white, so the light windows stand out.
  lightDeep: { ...lightShadows, bg: "radial-gradient(1400px 900px at 50% 40%, #ECE8E1 0%, #E2DDD4 55%, #D6D0C5 100%)" },
  dark: { ...darkShadows, bg: "radial-gradient(1400px 900px at 50% 38%, #22201D 0%, #191816 55%, #121110 100%)" },
  // A step lighter, so the dark window stands out.
  darkSoft: { ...darkShadows, bg: "radial-gradient(1400px 900px at 50% 40%, #34312C 0%, #2A2824 55%, #201E1B 100%)" },
};

// The captions, identical to packaging/store-listing.md. `look` is a key of `themes`; "split" is light and dark
// on either side of a diagonal.
const shots = [
  { n: 1, name: "main", look: "split", caption: "Easily manage color profiles and HDR" },
  { n: 2, name: "tray", look: "lightDeep", caption: "Switch color profiles from the tray menu" },
  { n: 3, name: "gamut", look: "darkSoft", caption: "Visually compare your profiles" },
  { n: 4, name: "profiles", look: "lightDeep", caption: "View and manage all the installed profiles" },
  { n: 5, name: "hdr", look: "darkSoft", caption: "Finely tune HDR" },
];

/** Light side top-left, dark side bottom-right. */
const SPLIT = "polygon(62% 0, 100% 0, 100% 100%, 38% 100%)";

/** An image at its pixel size, clipped to `radius`; its top is set by the page script (`data-stage`). */
const pane = (img, radius, shadow, extraImgStyle = "") =>
  `<div class="pane" data-stage style="left:${Math.round((W - img.w) / 2)}px;width:${img.w}px;height:${img.h}px;border-radius:${radius}px;box-shadow:${shadow}"><img src="${img.src}" width="${img.w}" height="${img.h}" style="${extraImgStyle}"></div>`;

/** The mock taskbar corner with the tray menu open above the Spectrum icon, as one card of IMG_H. */
async function trayCard(themeName, t) {
  // Card: a padding of 12 logical px above the menu, the menu, 12 px, then the 48 px taskbar.
  const s = Math.floor((IMG_H / (244 + 72)) * 100) / 100;
  const menu = await render("traymenu", themeName === "lightDeep" ? "light" : themeName, s, false);
  const cardW = 1400;
  const barH = Math.round(48 * s);
  const barT = IMG_H - barH;
  const iconCx = cardW / 2;
  const menuX = iconCx - Math.round(menu.w / 2);
  const menuY = barT - Math.round(12 * s) - menu.h;
  const sq = Math.round(26 * s);
  const gap = Math.round(14 * s);
  const apps = [0.18, 0.18, 0.18, 0.34]
    .map((a, i) => `<i style="left:${iconCx - Math.round(150 * s) - (4 - i) * (sq + gap) + gap}px;top:${(barH - sq) / 2}px;width:${sq}px;height:${sq}px;opacity:${a}"></i>`)
    .join("");
  const hov = Math.round(36 * s);
  const isz = Math.round(20 * s);
  const right = iconCx + Math.round(120 * s);
  const bh = Math.round(6 * s);
  return (
    `<div class="pane card" data-stage style="left:${(W - cardW) / 2}px;width:${cardW}px;height:${IMG_H}px;border-radius:16px;background:${t.desk};box-shadow:${t.win}">` +
    `<div class="pane" style="left:${menuX}px;top:${menuY}px;width:${menu.w}px;height:${menu.h}px;border-radius:${4 * s}px;box-shadow:${t.menu}"><img src="${menu.src}" width="${menu.w}" height="${menu.h}"></div>` +
    `<div class="bar" style="top:${barT}px;height:${barH}px;background:${t.bar};border-top:1px solid ${t.barLine}">${apps}` +
    `<b style="left:${iconCx - hov / 2}px;top:${(barH - hov) / 2}px;width:${hov}px;height:${hov}px;background:${t.hover}"></b>` +
    `<span style="left:${iconCx - isz / 2}px;top:${(barH - isz) / 2}px">${prismSvg(isz, { viewBox: SMALL_VIEWBOX, id: "t" })}</span>` +
    `<u style="left:${right - Math.round(44 * s)}px;top:${barH / 2 - Math.round(9 * s)}px;width:${Math.round(44 * s)}px;height:${bh}px;opacity:.55;background:${t.barDim}"></u>` +
    `<u style="left:${right - Math.round(58 * s)}px;top:${barH / 2 + Math.round(3 * s)}px;width:${Math.round(58 * s)}px;height:${bh}px;opacity:.36;background:${t.barDim}"></u>` +
    `</div></div>`
  );
}

/** The screenshot body of `shot` in theme `themeName`. */
async function body(shot, themeName) {
  const t = themes[themeName];
  const theme = themeName.startsWith("dark") ? "dark" : "light";
  if (shot.name === "tray") return trayCard(themeName, t);
  if (shot.name === "hdr") {
    // The HDR section of the main window as a card of the window surface. The crop starts on the divider above
    // the section; its top 2 logical px (the line and its gap) are left out and 12 px of surface are added below.
    const h = (await height1x("hdr", false)) - 2 + 12;
    const s = IMG_H / h;
    const cut = Math.round(2 * s);
    const img = await render("hdr", theme, s, false, Math.round(12 * s));
    const card = { ...img, h: img.h - cut };
    return pane(card, Math.round(8 * s), t.win, `margin-top:-${cut}px`);
  }
  const surface = shot.name === "main" ? "main-simple" : shot.name;
  const s = IMG_H / (await height1x(surface, true));
  const img = await render(surface, theme, s, true);
  return pane(img, Math.round(8 * s), t.win);
}

/** One full-frame layer: background, caption and screenshot. */
const layer = (t, caption, inner, clip = "") =>
  `<section style="background:${t.bg};color:${t.ink}${clip ? `;clip-path:${clip}` : ""}"><h1 data-cap><span data-base></span>${caption}</h1>${inner}</section>`;

// Places the caption and every screenshot so the three gaps are equal, measured on the caption's ink.
const placeScript = `
document.fonts.ready.then(() => {
  const h1 = document.querySelector("[data-cap]");
  const cs = getComputedStyle(h1);
  const ctx = document.createElement("canvas").getContext("2d");
  ctx.font = cs.fontWeight + " ${CAPTION_PX}px 'Archivo Variable'";
  ctx.fontStretch = "semi-expanded";
  const m = ctx.measureText(h1.textContent);
  const asc = m.actualBoundingBoxAscent, ink = asc + m.actualBoundingBoxDescent;
  const g = (${H} - ink - ${IMG_H}) / 3;
  const base = h1.querySelector("[data-base]").getBoundingClientRect().top - h1.getBoundingClientRect().top;
  for (const c of document.querySelectorAll("[data-cap]")) c.style.top = (g + asc - base) + "px";
  for (const p of document.querySelectorAll("[data-stage]")) p.style.top = Math.round(2 * g + ink) + "px";
});`;

async function compose(shot) {
  let layers;
  if (shot.look === "split") {
    layers = layer(themes.light, shot.caption, await body(shot, "light")) + layer(themes.dark, shot.caption, await body(shot, "dark"), SPLIT);
  } else {
    layers = layer(themes[shot.look], shot.caption, await body(shot, shot.look));
  }
  const html = `<!doctype html><meta charset="utf-8"><style>${FONT_CSS}
*{box-sizing:border-box;margin:0}
html,body{width:${W}px;height:${H}px;overflow:hidden}
body{position:relative;font-family:"Archivo Variable",sans-serif}
section{position:absolute;inset:0}
h1{position:absolute;left:0;right:0;top:0;text-align:center;font-weight:650;font-stretch:112.5%;font-size:${CAPTION_PX}px;line-height:1;letter-spacing:-.01em;white-space:nowrap}
h1 [data-base]{display:inline-block;width:0;height:0}
.pane{position:absolute;overflow:hidden;isolation:isolate}
.pane img{display:block;image-rendering:pixelated}
.bar{position:absolute;left:0;right:0}
.bar>*{position:absolute;display:block}
.bar i{border-radius:18px;background:#5E5850}
.bar b{border-radius:15px}
.bar u{border-radius:8px}
.bar span svg{display:block}
</style>
${layers}
<script>${placeScript}</script>`;
  const out = join(outDir, `store-${shot.n}-${shot.name}.png`);
  screenshot(html, out, W, H);
  const m = await sharp(out).metadata();
  if (m.width !== W || m.height !== H) throw new Error(`${out} is ${m.width}x${m.height}`);
  console.log("wrote", out);
}

try {
  // One set now: drop the light and dark pairs of earlier runs.
  for (const f of readdirSync(outDir)) if (/^store-\d-[a-z]+-(light|dark)\.png$/.test(f)) rmSync(join(outDir, f));
  for (const shot of shots) await compose(shot);
} finally {
  rmSync(work, { recursive: true, force: true });
}
