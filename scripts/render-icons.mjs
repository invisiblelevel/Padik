// Renders the Padik 1.0A icon set from vector sources with the locally installed Edge.
// Usage: node scripts/render-icons.mjs
// Then: npx tauri icon src-tauri/icons/src/padik-icon-manifest.json
import { chromium } from 'playwright-core';
import fs from 'node:fs';
import path from 'node:path';

const edgeCandidates = [
  process.env.EDGE_PATH,
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Microsoft/Edge/Application/msedge.exe',
].filter(Boolean);
const executablePath = edgeCandidates.find((p) => fs.existsSync(p));
if (!executablePath) throw new Error('Microsoft Edge was not found; set EDGE_PATH.');

const src = 'src-tauri/icons/src';
const masterSvg = fs.readFileSync(path.join(src, 'padik-icon.svg'), 'utf8');
const defs = masterSvg.match(/<defs>([\s\S]*?)<\/defs>/)?.[1];
if (!defs) throw new Error('Master SVG has no <defs>.');
const start = masterSvg.indexOf('<g id="padik-artwork">');
if (start < 0) throw new Error('Master SVG has no padik-artwork group.');
const end = masterSvg.lastIndexOf('</g>', masterSvg.lastIndexOf('</svg>'));
if (end < start) throw new Error('Cannot find the end of padik-artwork.');
const artwork = masterSvg.slice(start, end + 4);
const foregroundSvg = `<svg xmlns="http://www.w3.org/2000/svg" width="432" height="432" viewBox="0 0 432 432"><defs>${defs}</defs><g transform="translate(216 216) scale(0.34) translate(-558 -521)">${artwork}</g></svg>`;
fs.writeFileSync(path.join(src, 'padik-android-foreground.svg'), foregroundSvg);
fs.writeFileSync('public/favicon.svg', masterSvg);

const browser = await chromium.launch({ executablePath, headless: true });
const render = async (svgFile, outFile, width, height) => {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
  const svg = fs.readFileSync(svgFile, 'utf8');
  await page.setContent(`<style>html,body{margin:0;padding:0;background:transparent;overflow:hidden}svg{display:block;width:${width}px;height:${height}px}</style>${svg}`);
  await page.screenshot({ path: outFile, omitBackground: true, clip: { x: 0, y: 0, width, height } });
  await page.close();
  console.log('rendered', outFile);
};
await render(path.join(src, 'padik-icon.svg'), path.join(src, 'padik-icon-1024.png'), 1024, 1024);
await render(path.join(src, 'padik-android-background.svg'), path.join(src, 'padik-android-background-432.png'), 432, 432);
await render(path.join(src, 'padik-android-foreground.svg'), path.join(src, 'padik-android-foreground-432.png'), 432, 432);
await browser.close();

const manifest = {
  default: 'padik-icon-1024.png',
  bg_color: '#0b1c15',
  android_bg: 'padik-android-background-432.png',
  android_fg: 'padik-android-foreground-432.png',
  android_fg_scale: 100,
};
fs.writeFileSync(path.join(src, 'padik-icon-manifest.json'), JSON.stringify(manifest, null, 2));
console.log('wrote manifest', path.join(src, 'padik-icon-manifest.json'));
