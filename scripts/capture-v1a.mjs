// Final documentation screenshot capture for Padik 1.0A.
// Requires `npm run tauri dev` with CDP on port 9222.
// English screenshots go to docs/screenshots/v1a/en, Russian to .../ru.
import { chromium } from 'playwright-core';
import fs from 'node:fs';

const browser = await chromium.connectOverCDP('http://127.0.0.1:9222');
const page = browser.contexts().flatMap((c) => c.pages()).find((p) => p.url().includes('5173')) ?? browser.contexts()[0].pages()[0];
const errors = [];
page.on('pageerror', (e) => { errors.push(e.message); console.log('PAGEERROR', e.message); });
page.on('console', (m) => { if (m.type() === 'error') { errors.push(m.text()); console.log('CONSOLE', m.text()); } });

const demoProfile = {
  coins: 2380,
  games: 74, wins: 45, losses: 29,
  durakGames: 55, durakWins: 32, pokerGames: 19, pokerWins: 13,
  currentStreak: 2, bestStreak: 7,
  hardWins: 12, bigHardWins: 2, pagonWins: 3, pagonAgainst: 4, pokerAllInWins: 1, maxCoins: 2380,
  unlocked: ['seed_pack', 'beer_bottle', 'pagon_slinger'],
  unlockedAt: { seed_pack: '2026-12-01T18:00:00.000Z', beer_bottle: '2026-12-12T19:30:00.000Z', pagon_slinger: '2026-12-19T21:10:00.000Z' },
};

async function capture(lang) {
  const dir = `docs/screenshots/v1a/${lang}`;
  fs.mkdirSync(dir, { recursive: true });
  const shot = async (name) => { await page.waitForTimeout(300); await page.screenshot({ path: `${dir}/${name}.png` }); console.log(lang, 'shot', name); };
  const settings = { uiScale: 100, cardScale: 100, localeMode: lang, tableTheme: 'random', botBanterEnabled: true, musicEnabled: true, musicVolume: 55, soundOn: true };
  await page.setViewportSize({ width: 1360, height: 860 });
  await page.evaluate(({ settings, demoProfile }) => {
    localStorage.setItem('padik.settings.v1', JSON.stringify(settings));
    localStorage.setItem('padik.profile.v1', JSON.stringify(demoProfile));
    localStorage.removeItem('padik.playerName');
  }, { settings, demoProfile });
  await page.reload({ waitUntil: 'domcontentloaded' });
  await page.waitForSelector('.menu-screen');
  await page.waitForTimeout(1200);
  await shot('menu');

  await page.locator('.foot-profile').click();
  await page.waitForSelector('.profile-card');
  await shot('profile');
  await page.locator('.profile-foot .btn').click();
  await page.waitForTimeout(200);

  await page.locator('.top-icon').nth(1).click();
  await page.waitForSelector('.settings-card');
  await shot('settings');
  await page.locator('.modal-close').first().click();
  await page.waitForTimeout(200);

  await page.locator('.menu-foot .foot-link').first().click();
  await page.waitForSelector('.about-card');
  await shot('about');
  await page.locator('.about-actions .btn-primary').click();
  await page.waitForTimeout(220);
  await shot('support');
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(350);
  await shot('support-mobile');
  await page.setViewportSize({ width: 1360, height: 860 });
  await page.waitForTimeout(250);
  await page.locator('.about-head .modal-close').last().click();
  await page.waitForTimeout(200);

  await page.locator('.top-icon').nth(1).click();
  await page.waitForSelector('.settings-card');
  await page.locator('.settings-footer-right .btn-secondary').click();
  await page.waitForSelector('.rules-card');
  await shot('rules-durak');
  await page.locator('.rules-tab').nth(2).click();
  await shot('rules-luck');
  await page.locator('.rules-footer .btn-primary').click();
  await page.waitForTimeout(200);

  await page.locator('.hero-btn').first().click();
  await page.waitForSelector('.picker-screen');
  await shot('picker');
  // Spider Solitaire is reachable from the offline picker.
  await page.locator('.solitaire-teaser').click();
  await page.waitForSelector('.sol-screen');
  await page.waitForTimeout(650);
  await shot('solitaire');
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(450);
  await shot('solitaire-mobile');
  await page.setViewportSize({ width: 1360, height: 860 });
  await page.waitForTimeout(250);
  await page.locator('.sol-back-btn').click();
  await page.waitForSelector('.menu-screen');
  await page.waitForTimeout(300);
  await page.locator('.hero-btn').first().click();
  await page.waitForSelector('.picker-screen');
  await page.waitForTimeout(250);
  await page.locator('.submit-btn').click();
  await page.waitForSelector('.lobby-screen');
  await page.locator('.bot-card').first().click();
  await page.waitForTimeout(450);
  await shot('lobby');
  await page.locator('.start-panel .start-btn').click();
  await page.waitForSelector('.durak-screen');
  await page.waitForTimeout(1200);
  await shot('durak');
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(550);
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
  await page.waitForTimeout(400);

  await page.locator('.hero-btn').first().click();
  await page.waitForSelector('.picker-screen');
  await page.locator('.game-tile.poker').click();
  await page.waitForTimeout(180);
  await page.locator('.submit-btn').click();
  await page.waitForSelector('.lobby-screen');
  await page.locator('.bot-card').first().click();
  await page.waitForTimeout(450);
  await page.locator('.start-panel .start-btn').click();
  await page.waitForSelector('.poker-screen');
  await page.waitForTimeout(1200);
  await shot('poker');
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(550);
  await shot('poker-mobile');
  await page.setViewportSize({ width: 1360, height: 860 });
  await page.waitForTimeout(300);
  await page.locator('.top-btn.exit-btn').click();
  await page.waitForSelector('.leave-modal');
  await page.locator('.leave-modal .btn-danger').click();
  await page.waitForSelector('.menu-screen');
  await page.waitForTimeout(400);
}

await capture('en');
await capture('ru');
console.log('capture finished, errors:', errors.length);
await browser.close();
