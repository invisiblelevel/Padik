import { chromium } from 'playwright-core';
import fs from 'node:fs';

fs.mkdirSync('artifacts', { recursive: true });
const browser = await chromium.connectOverCDP('http://127.0.0.1:9222');
const pages = browser.contexts().flatMap((c) => c.pages());
const page = pages.find((p) => p.url().includes('5173')) ?? pages[0];
const errors = [];
page.on('console', (msg) => { if (msg.type() === 'error') { errors.push(msg.text()); console.log('CONSOLE ERROR:', msg.text()); } });
page.on('pageerror', (err) => { errors.push(err.message); console.log('PAGE ERROR:', err.message); });
const log = (...a) => console.log(...a);
const shot = async (name) => { await page.waitForTimeout(250); await page.screenshot({ path: `artifacts/${name}.png` }); log('shot', name); };

await page.setViewportSize({ width: 1360, height: 860 });
await page.goto('http://localhost:5173/', { waitUntil: 'domcontentloaded' });
await page.waitForSelector('.menu-screen');
await page.getByRole('button', { name: /Сесть за стол/ }).click();
await page.waitForSelector('.picker-screen');
await page.locator('.game-tile.poker').click();
await page.waitForTimeout(150);
await shot('picker-poker-selected-desktop');
await page.getByRole('button', { name: /Собрать стол/ }).click();
await page.waitForSelector('.lobby-screen');
await page.waitForTimeout(250);
await shot('lobby-poker-empty-desktop');
await page.getByRole('button', { name: /Добавить бота: Серёга/ }).click();
await page.waitForFunction(() => document.querySelectorAll('.seat-card:not(.empty)').length >= 2);
await page.getByRole('button', { name: /Добавить бота: Мастер/ }).click();
await page.waitForFunction(() => document.querySelectorAll('.seat-card:not(.empty)').length >= 3);
await shot('lobby-poker-desktop');
await page.setViewportSize({ width: 390, height: 844 });
await shot('lobby-poker-mobile');
log('lobby-poker mobile', await page.evaluate(() => ({ sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth, dock: !!document.querySelector('.mobile-start-dock'), enabled: !document.querySelector('.mobile-start-dock .start-btn')?.disabled })));
await page.locator('.mobile-start-dock .start-btn').click();
await page.waitForSelector('.poker-screen', { timeout: 8000 });
await page.waitForTimeout(800);
await shot('poker-start-mobile');
log('poker mobile overflow', await page.evaluate(() => ({ sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth, sh: document.documentElement.scrollHeight, ch: document.documentElement.clientHeight, turn: document.querySelector('.turn-pill')?.textContent, cards: document.querySelectorAll('.my-hole-cards .playing-card').length, table: document.querySelector('.poker-table-rim')?.getBoundingClientRect().toJSON() })));
await page.setViewportSize({ width: 1360, height: 860 });
await shot('poker-start-desktop');
log('poker start', await page.locator('.turn-pill').textContent(), 'buttons', await page.locator('.poker-action-row .action-btn').allTextContents());

const visible = async (sel) => (await page.locator(sel).count()) > 0 && !(await page.locator(sel).first().isHidden());
async function playStep(index) {
  if (await visible('.hand-over-bar')) return 'hand_over';
  if (await visible('.result-overlay')) return 'finished';
  if (await visible('.turn-pill.mine')) {
    if (await visible('.poker-action-row .raise-btn')) {
      if (index === 1) {
        await page.locator('.poker-action-row .raise-btn').click();
        await page.waitForSelector('.raise-sheet');
        await shot('poker-raise-desktop');
        await page.setViewportSize({ width: 390, height: 844 });
        await shot('poker-raise-mobile');
        await page.setViewportSize({ width: 1360, height: 860 });
        // Choose a half-pot raise and confirm.
        await page.locator('.raise-quick button').first().click();
        await page.waitForTimeout(100);
        await page.locator('.raise-actions .btn-primary').click();
        await page.waitForTimeout(700);
        return 'raised';
      }
    }
    const passive = page.locator('.poker-action-row .action-btn:not(.fold-btn):not(.raise-btn)');
    if (await passive.count()) {
      log('passive action:', (await passive.first().textContent()).trim(), 'street', await page.locator('.table-street').textContent());
      await passive.first().click();
      await page.waitForTimeout(700);
      return 'checked_or_called';
    }
    return 'no-passive-control';
  }
  await page.waitForTimeout(500);
  return 'waiting';
}

for (let i = 0; i < 10; i++) {
  if ((await page.locator('.poker-screen').count()) === 0) break;
  const res = await playStep(i);
  log('poker step', i, res, 'turn:', await page.locator('.turn-pill').textContent().catch(() => ''));
  if (i === 0) await shot('poker-after-action-desktop');
  if (res === 'hand_over' || res === 'finished') break;
  if (res === 'waiting') await page.waitForTimeout(200);
}
if (await page.locator('.poker-screen').count()) {
  await shot('poker-progress-desktop');
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(200);
  await shot('poker-progress-mobile');
  log('poker progress mobile overflow', await page.evaluate(() => ({ sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth, sh: document.documentElement.scrollHeight, ch: document.documentElement.clientHeight })));
  await page.setViewportSize({ width: 1360, height: 860 });
  if (await visible('.hand-over-bar')) {
    await shot('poker-handover-desktop');
    await page.locator('.hand-over-actions .btn-primary').click().catch(() => {});
    await page.waitForTimeout(700);
    await shot('poker-next-hand-desktop');
  }
}

console.log('ERRORS', errors.length, errors.slice(0, 8));
await browser.close();
