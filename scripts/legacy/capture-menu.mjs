import { chromium } from 'playwright-core';
import fs from 'node:fs';

fs.mkdirSync('artifacts', { recursive: true });
const browser = await chromium.connectOverCDP('http://127.0.0.1:9222');
const pages = browser.contexts().flatMap((c) => c.pages());
const page = pages.find((p) => p.url().includes('5173')) ?? pages[0];
page.on('console', (msg) => { if (msg.type() === 'error') console.log('CONSOLE', msg.text()); });
page.on('pageerror', (err) => console.log('PAGEERROR', err.message));
await page.waitForTimeout(600);
await page.screenshot({ path: 'artifacts/menu-desktop.png' });
console.log('viewport', await page.evaluate(() => ({ w: innerWidth, h: innerHeight, dpr: devicePixelRatio, title: document.title })));
console.log('h1', await page.locator('h1').first().textContent());
console.log('buttons', await page.locator('button').allTextContents());
await page.setViewportSize({ width: 390, height: 844 });
await page.waitForTimeout(400);
await page.screenshot({ path: 'artifacts/menu-mobile.png' });
console.log('mobile overflow', await page.evaluate(() => ({
  sw: document.documentElement.scrollWidth,
  cw: document.documentElement.clientWidth,
  sh: document.documentElement.scrollHeight,
  ch: document.documentElement.clientHeight,
  body: document.body.scrollHeight,
})));
await browser.close();
