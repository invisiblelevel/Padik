import { chromium } from 'playwright-core';
import fs from 'node:fs';

fs.mkdirSync('artifacts', { recursive: true });
const browser = await chromium.connectOverCDP('http://127.0.0.1:9222');
const page = browser.contexts().flatMap((c) => c.pages())[0];
const errors = [];
page.on('console', (m) => { if (m.type() === 'error') { errors.push(m.text()); console.log('CONSOLE ERROR:', m.text()); } });
page.on('pageerror', (e) => { errors.push(e.message); console.log('PAGE ERROR:', e.message); });
const log = (...a) => console.log(...a);
const shot = async (name) => { await page.waitForTimeout(250); await page.screenshot({ path: `artifacts/${name}.png` }); log('shot', name); };
const visible = async (sel) => (await page.locator(sel).count()) > 0 && !(await page.locator(sel).first().isHidden());

await page.setViewportSize({ width: 1360, height: 860 });
await page.reload({ waitUntil: 'domcontentloaded' });
await page.waitForSelector('.menu-screen');
await page.waitForTimeout(700);
log('release url:', page.url(), 'title:', await page.title());
await shot('final-menu-desktop');

await page.getByRole('button', { name: /Сесть за стол/ }).click();
await page.waitForSelector('.picker-screen');
await page.getByRole('button', { name: /Собрать стол/ }).click();
await page.waitForSelector('.lobby-screen');
await page.getByRole('button', { name: /Добавить бота: Васян/ }).click();
await page.waitForFunction(() => document.querySelectorAll('.seat-card:not(.empty)').length >= 2);
await page.locator('.start-panel .start-btn').click();
await page.waitForSelector('.durak-screen', { timeout: 8000 });
await page.waitForTimeout(600);
// Let the luck banner finish so final shots show all seats.
if (await visible('.luck-banner')) await page.waitForTimeout(3800);
await shot('final-durak-desktop');
await page.setViewportSize({ width: 390, height: 844 });
await page.waitForTimeout(300);
await shot('final-durak-mobile');
log('durak mobile overflow:', await page.evaluate(() => ({ sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth, sh: document.documentElement.scrollHeight, ch: document.documentElement.clientHeight })));
await page.setViewportSize({ width: 1360, height: 860 });
await page.waitForTimeout(200);

async function step() {
  if (await visible('.result-overlay')) return 'finished';
  if (!(await visible('.turn-pill.mine'))) return 'waiting';
  if (await visible('.pair-target-btn')) {
    await page.locator('.pair-target-btn').first().click({ force: true });
    await page.waitForTimeout(260);
    return 'defend';
  }
  const take = page.locator('.action-buttons .action-btn', { hasText: 'Забрать' });
  if (await take.count()) {
    await take.click({ force: true });
    await page.waitForTimeout(110);
    if (await page.locator('.take-modal').count()) await page.locator('.take-modal .btn-danger').click({ force: true });
    await page.waitForTimeout(300);
    return 'take';
  }
  const cards = page.locator('.hand .playing-card');
  const n = await cards.count();
  const attack = page.locator('.action-buttons .action-btn', { hasText: 'Ходить' });
  const toss = page.locator('.action-buttons .action-btn', { hasText: 'Подкинуть' });
  for (let i = 0; i < n; i++) {
    await cards.nth(i).click({ force: true });
    await page.waitForTimeout(55);
    if (await attack.count() && !(await attack.isDisabled())) {
      await attack.click({ force: true });
      await page.waitForTimeout(330);
      return 'attack';
    }
    if (await toss.count() && !(await toss.isDisabled())) {
      await toss.click({ force: true });
      await page.waitForTimeout(330);
      return 'toss';
    }
  }
  const pass = page.locator('.action-buttons .action-btn', { hasText: 'Бито' });
  if (await pass.count()) {
    await pass.click({ force: true });
    await page.waitForTimeout(330);
    return 'pass';
  }
  return 'stuck';
}

let finished = false;
let actions = 0;
const counts = {};
for (let i = 0; i < 140 && actions < 120; i++) {
  if (await visible('.result-overlay')) { finished = true; break; }
  const res = await step();
  counts[res] = (counts[res] || 0) + 1;
  if (['defend', 'take', 'attack', 'toss', 'pass'].includes(res)) actions += 1;
  if (i % 15 === 0) log('durak release', i, res, 'turn:', (await page.locator('.turn-pill').textContent().catch(() => '')).trim());
  if (res === 'waiting') await page.waitForTimeout(150);
  if (res === 'stuck') { log('stuck controls:', await page.locator('.action-buttons').textContent().catch(() => '')); break; }
}
finished = await visible('.result-overlay');
log('Durak finished?', finished, 'actions', actions, counts);
if (finished) {
  await page.waitForTimeout(300);
  await shot('final-durak-result-desktop');
  await page.setViewportSize({ width: 390, height: 844 });
  await shot('final-durak-result-mobile');
  await page.setViewportSize({ width: 1360, height: 860 });
  const rematch = page.locator('.result-card .result-primary');
  if (await rematch.count()) {
    await rematch.click();
    await page.waitForTimeout(700);
    log('after rematch overlay?', await visible('.result-overlay'), 'cards:', await page.locator('.hand .playing-card').count());
    await shot('final-durak-rematch-desktop');
  }
}
// Leave whatever the current state is.
if (await visible('.result-overlay')) {
  await page.locator('.result-exit').click();
} else {
  await page.locator('.top-btn.exit-btn').click();
  await page.waitForSelector('#leave-game-title');
  await page.locator('.leave-modal .btn-danger').click();
}
await page.waitForSelector('.menu-screen', { timeout: 7000 });
log('back at menu after Durak release run');
console.log('ERRORS', errors.length, errors.slice(0, 8));
await browser.close();
