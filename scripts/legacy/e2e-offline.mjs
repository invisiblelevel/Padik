import { chromium } from 'playwright-core';
import fs from 'node:fs';

fs.mkdirSync('artifacts', { recursive: true });
const browser = await chromium.connectOverCDP('http://127.0.0.1:9222');
const pages = browser.contexts().flatMap((c) => c.pages());
const page = pages.find((p) => p.url().includes('5173')) ?? pages[0];
const errors = [];
page.on('console', (msg) => { if (msg.type() === 'error') { errors.push(msg.text()); console.log('CONSOLE ERROR:', msg.text()); } });
page.on('pageerror', (err) => { errors.push(err.message); console.log('PAGE ERROR:', err.message); });

const shot = async (name) => { await page.waitForTimeout(250); await page.screenshot({ path: `artifacts/${name}.png` }); console.log('shot', name); };
const log = (...a) => console.log(...a);

await page.setViewportSize({ width: 1360, height: 860 });
await page.goto('http://localhost:5173/', { waitUntil: 'domcontentloaded' });
await page.waitForSelector('.menu-screen');
await page.waitForTimeout(500);

// Picker
await page.getByRole('button', { name: /Сесть за стол/ }).click();
await page.waitForSelector('.picker-screen');
await shot('picker-durak-desktop');
await page.setViewportSize({ width: 390, height: 844 });
await shot('picker-durak-mobile');
log('picker mobile overflow', await page.evaluate(() => ({ sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth, sh: document.documentElement.scrollHeight, ch: document.documentElement.clientHeight })));
await page.setViewportSize({ width: 1360, height: 860 });

// Pick poker just to screenshot its tile selected
await page.locator('.game-tile.poker').click();
await shot('picker-poker-desktop');
await page.locator('.game-tile.durak').click();

// Offline Durak lobby
await page.getByRole('button', { name: /Собрать стол/ }).click();
await page.waitForSelector('.lobby-screen', { timeout: 8000 });
await page.waitForTimeout(250);
await shot('lobby-empty-desktop');
log('lobby heading', await page.locator('.lobby-heading h1').textContent());

await page.getByRole('button', { name: /Добавить бота: Васян/ }).click();
await page.waitForFunction(() => document.querySelectorAll('.seat-card:not(.empty)').length >= 2);
await page.getByRole('button', { name: /Добавить бота: Серёга/ }).click();
await page.waitForFunction(() => document.querySelectorAll('.seat-card:not(.empty)').length >= 3);
await page.getByRole('button', { name: /Добавить бота: Мастер/ }).click();
await page.waitForFunction(() => document.querySelectorAll('.seat-card:not(.empty)').length >= 4);
await shot('lobby-full-desktop');
await page.setViewportSize({ width: 390, height: 844 });
await shot('lobby-full-mobile');
log('lobby mobile overflow', await page.evaluate(() => ({ sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth, sh: document.documentElement.scrollHeight, ch: document.documentElement.clientHeight })));
await page.setViewportSize({ width: 1360, height: 860 });

// Start Durak
await page.getByRole('button', { name: /Раздать карты/ }).click();
await page.waitForSelector('.durak-screen', { timeout: 8000 });
await page.waitForTimeout(700);
await shot('durak-start-desktop');
log('durak state', await page.locator('.turn-pill').textContent(), 'cards', await page.locator('.hand .playing-card').count());
await page.setViewportSize({ width: 390, height: 844 });
await shot('durak-start-mobile');
log('durak mobile overflow', await page.evaluate(() => ({ sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth, sh: document.documentElement.scrollHeight, ch: document.documentElement.clientHeight })));
await page.setViewportSize({ width: 1360, height: 860 });

// Play a few moves via UI if it is our turn.
async function playDurakStep() {
  const mine = await page.locator('.turn-pill.mine').count();
  if (!mine) return 'waiting';
  if (await page.locator('.result-overlay').count()) return 'finished';
  const text = await page.locator('.turn-pill').textContent();
  if (text.includes('отбивайся') || text.includes('крыть') || (await page.locator('.pair-target-btn').count()) > 0) {
    // Look for a hand card that beats something.
    const cards = page.locator('.hand .playing-card');
    const n = await cards.count();
    for (let i = 0; i < n; i++) {
      await cards.nth(i).click({ force: true });
      await page.waitForTimeout(90);
      if ((await page.locator('.pair-target-btn').count()) > 0) {
        await page.locator('.pair-target-btn').first().click({ force: true });
        await page.waitForTimeout(350);
        return 'defended';
      }
    }
    const take = page.locator('.action-buttons .action-btn', { hasText: 'Забрать' });
    if (await take.count()) {
      await take.click({ force: true });
      await page.waitForTimeout(120);
      if (await page.locator('.take-modal').count()) await page.locator('.take-modal .btn-danger').click({ force: true });
      await page.waitForTimeout(350);
      return 'took';
    }
    return 'no-defence-controls';
  }
  const attack = page.locator('.action-buttons .action-btn', { hasText: 'Ходить' });
  const toss = page.locator('.action-buttons .action-btn', { hasText: 'Подкинуть' });
  if (await attack.count()) {
    const cards = page.locator('.hand .playing-card');
    const n = await cards.count();
    for (let i = 0; i < n; i++) {
      await cards.nth(i).click({ force: true });
      await page.waitForTimeout(70);
      if (!(await attack.isDisabled())) {
        await attack.click({ force: true });
        await page.waitForTimeout(500);
        return 'attacked';
      }
    }
    return 'no-attack-card';
  }
  if (await toss.count()) {
    const cards = page.locator('.hand .playing-card');
    const n = await cards.count();
    for (let i = 0; i < n; i++) {
      await cards.nth(i).click({ force: true });
      await page.waitForTimeout(70);
      if (await toss.count() && !(await toss.isDisabled())) {
        await toss.click({ force: true });
        await page.waitForTimeout(500);
        return 'tossed';
      }
    }
    const pass = page.locator('.action-buttons .action-btn', { hasText: 'Бито' });
    if (await pass.count()) { await pass.click({ force: true }); await page.waitForTimeout(450); return 'passed'; }
    return 'no-toss-controls';
  }
  const pass = page.locator('.action-buttons .action-btn', { hasText: 'Бито' });
  if (await pass.count()) { await pass.click({ force: true }); await page.waitForTimeout(450); return 'passed'; }
  return 'unknown';
}

for (let i = 0; i < 12; i++) {
  if (await page.locator('.durak-screen').count() === 0) break;
  if (await page.locator('.result-overlay').count()) break;
  const outcome = await playDurakStep();
  log('durak action', i, outcome, await page.locator('.turn-pill').textContent().catch(() => ''));
  if (i === 1) await shot('durak-mid-desktop');
  if (outcome === 'waiting') await page.waitForTimeout(400);
  if (await page.locator('.result-overlay').count()) { await shot('durak-result-desktop'); break; }
}
if (await page.locator('.durak-screen').count()) {
  await shot('durak-after-moves-desktop');
  await page.locator('.top-btn', { hasText: 'Лента' }).click();
  await shot('durak-feed-desktop');
  await page.locator('.feed-drawer .modal-close').click();
  // Back to menu through the in-game leave modal.
  await page.locator('.top-btn.exit-btn').click();
  await page.waitForSelector('#leave-game-title');
  await page.locator('.leave-modal .btn-danger').click();
  await page.waitForSelector('.menu-screen', { timeout: 8000 });
  log('returned to menu');
}

console.log('ERRORS', errors.length, errors.slice(0, 5));
await browser.close();
