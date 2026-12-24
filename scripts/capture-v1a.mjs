// Final screenshot capture for Padik 1.0A via Tauri dev CDP (port 9222).
import { chromium } from 'playwright-core';
import fs from 'node:fs';

const outDir = 'docs/screenshots/v1a';
fs.mkdirSync(outDir, { recursive: true });
const browser = await chromium.connectOverCDP('http://127.0.0.1:9222');
const page = browser.contexts().flatMap((c) => c.pages()).find((p) => p.url().includes('5173')) ?? browser.contexts()[0].pages()[0];
page.on('pageerror', (e) => console.log('PAGEERROR', e.message));
page.on('console', (m) => { if (m.type() === 'error') console.log('CONSOLE', m.text()); });
const shot = async (name) => { await page.waitForTimeout(350); await page.screenshot({ path: `${outDir}/${name}.png` }); console.log('shot', name); };
const settings = { uiScale: 100, cardScale: 100, localeMode: 'ru', tableTheme: 'random', botBanterEnabled: true, musicEnabled: true, musicVolume: 55, soundOn: true };

await page.setViewportSize({ width: 1360, height: 860 });
await page.evaluate((s) => {
  localStorage.setItem('padik.settings.v1', JSON.stringify(s));
  localStorage.removeItem('padik.playerName');
}, settings);
await page.reload({ waitUntil: 'domcontentloaded' });
await page.waitForSelector('.menu-screen');
await page.waitForTimeout(1400);
await shot('menu-desktop');

await page.locator('.top-icon').nth(1).click();
await page.waitForSelector('.settings-card');
await shot('settings-desktop');
await page.locator('.modal-close').first().click();
await page.waitForTimeout(250);

// About the game and the support/donation modal.
await page.locator('.menu-foot .foot-link').first().click();
await page.waitForSelector('.about-card');
await shot('about-desktop');
await page.locator('.about-actions .btn-primary').click();
await page.waitForTimeout(250);
await shot('support-desktop');
await page.setViewportSize({ width: 390, height: 844 });
await page.waitForTimeout(400);
await shot('support-mobile');
await page.setViewportSize({ width: 1360, height: 860 });
await page.waitForTimeout(300);
await page.locator('.about-head .modal-close').last().click();
await page.waitForTimeout(250);

// Rules are reachable from Settings (the top-right info icon now opens About).
await page.locator('.top-icon').nth(1).click();
await page.waitForSelector('.settings-card');
await page.locator('.settings-footer-right .btn-secondary').click();
await page.waitForSelector('.rules-card');
await shot('rules-durak');
await page.locator('.rules-tab').nth(2).click();
await shot('rules-luck');
await page.locator('.rules-footer .btn-primary').click();
await page.waitForTimeout(250);

await page.locator('.hero-btn').first().click();
await page.waitForSelector('.picker-screen');
await shot('picker-desktop');
await page.locator('.submit-btn').click();
await page.waitForSelector('.lobby-screen');
await page.locator('.bot-card').first().click();
await page.waitForTimeout(500);
await shot('lobby-desktop');
await page.locator('.start-panel .start-btn').click();
await page.waitForSelector('.durak-screen');
await page.waitForTimeout(1300);
await shot('durak-desktop');

await page.setViewportSize({ width: 390, height: 844 });
await page.waitForTimeout(600);
await shot('durak-mobile');
await page.locator('.top-btn').first().click();
await page.waitForSelector('.settings-card');
await shot('settings-mobile');
await page.locator('.modal-close').first().click();
await page.waitForTimeout(200);
await page.locator('.top-btn.exit-btn').click();
await page.waitForSelector('.leave-modal');
await page.locator('.leave-modal .btn-danger').click();
await page.waitForSelector('.menu-screen');
await page.setViewportSize({ width: 1360, height: 860 });
await page.waitForTimeout(500);

await page.locator('.hero-btn').first().click();
await page.waitForSelector('.picker-screen');
await page.locator('.game-tile.poker').click();
await page.waitForTimeout(220);
await page.locator('.submit-btn').click();
await page.waitForSelector('.lobby-screen');
await page.locator('.bot-card').first().click();
await page.waitForTimeout(500);
await page.locator('.start-panel .start-btn').click();
await page.waitForSelector('.poker-screen');
await page.waitForTimeout(1300);
await shot('poker-desktop');
await page.setViewportSize({ width: 390, height: 844 });
await page.waitForTimeout(600);
await shot('poker-mobile');
await page.setViewportSize({ width: 1360, height: 860 });
await page.waitForTimeout(350);
await page.locator('.top-btn.exit-btn').click();
await page.waitForSelector('.leave-modal');
await page.locator('.leave-modal .btn-danger').click();
await page.waitForSelector('.menu-screen');
await page.waitForTimeout(350);

// English menu proof, then restore Russian so the shipped default on this PC stays RU.
await page.locator('.top-icon').nth(1).click();
await page.waitForSelector('.settings-card');
await page.locator('.lang-btn').nth(1).click();
await page.waitForTimeout(250);
await page.locator('.modal-close').first().click();
await shot('menu-en');
await page.locator('.top-icon').nth(1).click();
await page.waitForSelector('.settings-card');
await page.locator('.lang-btn').nth(2).click();
await page.waitForTimeout(220);
await page.locator('.modal-close').first().click();
await page.waitForTimeout(250);

console.log('current settings', await page.evaluate(() => localStorage.getItem('padik.settings.v1')));
await browser.close();
