import { chromium } from 'playwright-core';
import fs from 'node:fs';

fs.mkdirSync('artifacts', { recursive: true });
const browser = await chromium.launch({ executablePath: 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', headless: true, args: ['--no-sandbox'] });
const ctx = await browser.newContext({ viewport: { width: 1360, height: 860 } });
const page = await ctx.newPage();
const errors = [];
page.on('console', (m) => { if (m.type() === 'error') { errors.push(m.text()); console.log('ERROR', m.text()); } });
page.on('pageerror', (e) => { errors.push(e.message); console.log('PAGEERROR', e.message); });
const shot = async (name) => { await page.waitForTimeout(250); await page.screenshot({ path: `artifacts/${name}.png` }); console.log('shot', name); };
await page.goto('http://127.0.0.1:4173/', { waitUntil: 'domcontentloaded' });
await page.waitForSelector('.menu-screen');
await page.waitForTimeout(400);
await page.getByRole('button', { name: /Правила/ }).click();
await page.waitForSelector('.rules-card');
await shot('rules-durak-desktop');
for (const tab of ['Холдем', 'Фарт', 'Сеть']) {
  await page.locator('.rules-tab', { hasText: tab }).click();
  await shot(`rules-${tab === 'Холдем' ? 'poker' : tab === 'Фарт' ? 'luck' : 'network'}-desktop`);
}
await page.locator('.rules-tab', { hasText: 'Дурак' }).click();
await page.setViewportSize({ width: 390, height: 844 });
await shot('rules-durak-mobile');
console.log('rules mobile', await page.evaluate(() => ({ sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth, card: document.querySelector('.rules-card')?.getBoundingClientRect().toJSON() })));
await page.keyboard.press('Escape');
await page.setViewportSize({ width: 1360, height: 860 });
await page.getByRole('button', { name: /По сети/ }).click();
await page.waitForSelector('.picker-screen');
await page.locator('.net-tab', { hasText: 'Подключиться' }).click();
await page.waitForSelector('#join-address');
await shot('picker-join-desktop');
await page.setViewportSize({ width: 390, height: 844 });
await shot('picker-join-mobile');
console.log('join mobile', await page.evaluate(() => ({ sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth, sh: document.documentElement.scrollHeight, ch: document.documentElement.clientHeight })));
console.log('ERRORS', errors.length, errors.slice(0, 5));
await browser.close();
