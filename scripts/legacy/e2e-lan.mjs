import { chromium } from 'playwright-core';
import fs from 'node:fs';

fs.mkdirSync('artifacts', { recursive: true });
const edgePath = 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe';
const log = (...a) => console.log(...a);
const shot = async (page, name) => { await page.waitForTimeout(250); await page.screenshot({ path: `artifacts/${name}.png` }); log('shot', name); };

// Host inside the real Tauri window.
const cdp = await chromium.connectOverCDP('http://127.0.0.1:9222');
const pages = cdp.contexts().flatMap((c) => c.pages());
const host = pages.find((p) => p.url().includes('5173')) ?? pages[0];
const errors = [];
const watch = (page, label) => {
  page.on('console', (msg) => { if (msg.type() === 'error') { errors.push(`${label}: ${msg.text()}`); console.log(`${label} CONSOLE ERROR:`, msg.text()); } });
  page.on('pageerror', (err) => { errors.push(`${label}: ${err.message}`); console.log(`${label} PAGE ERROR:`, err.message); });
};
watch(host, 'host');

await host.setViewportSize({ width: 1360, height: 860 });
await host.goto('http://localhost:5173/', { waitUntil: 'domcontentloaded' });
await host.waitForSelector('.menu-screen');

// Second real frontend in headless Edge (not Tauri): network client path works in any WebView/browser.
const edge = await chromium.launch({ executablePath: edgePath, headless: true, args: ['--no-sandbox', '--disable-dev-shm-usage'] });
const clientCtx = await edge.newContext({ viewport: { width: 1360, height: 860 } });
const guest = await clientCtx.newPage();
watch(guest, 'guest');
await guest.goto('http://localhost:5173/', { waitUntil: 'domcontentloaded' });
await guest.waitForSelector('.menu-screen');

// Host opens a LAN table through the UI.
await host.getByRole('button', { name: /По сети/ }).click();
await host.waitForSelector('.picker-screen');
await host.waitForTimeout(250);
await shot(host, 'lan-picker-host-desktop');
log('host tab', await host.locator('.net-tab.active').textContent());
await host.getByRole('button', { name: /Открыть стол/ }).click();
await host.waitForSelector('.lobby-screen', { timeout: 10000 });
await host.waitForSelector('.network-panel .address-box code', { timeout: 10000 });
let address = (await host.locator('.network-panel .address-box code').textContent()).trim();
log('host address', address);
await shot(host, 'lan-host-lobby-empty-desktop');
await host.setViewportSize({ width: 390, height: 844 });
await shot(host, 'lan-host-lobby-empty-mobile');
log('host lobby mobile overflow', await host.evaluate(() => ({ sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth })));
await host.setViewportSize({ width: 1360, height: 860 });

// Guest chooses the join tab and enters the address.
await guest.getByRole('button', { name: /По сети/ }).click();
await guest.waitForSelector('.picker-screen');
await guest.locator('.net-tab', { hasText: 'Подключиться' }).click();
await guest.waitForSelector('#join-address');
await guest.fill('#join-address', address);
await guest.fill('#join-name', 'Кент');
await shot(guest, 'lan-guest-picker-desktop');
let joined = false;
for (const candidate of [address, address.replace(/^[^:]+/, '127.0.0.1')]) {
  if (joined) break;
  if (candidate !== address) {
    log('retrying via loopback', candidate);
    await guest.fill('#join-address', candidate);
  }
  await guest.getByRole('button', { name: /Подключиться/ }).last().click();
  try {
    await guest.waitForSelector('.lobby-screen', { timeout: 5000 });
    joined = true;
  } catch {
    const toast = await guest.locator('.toast-text').textContent().catch(() => '');
    log('guest join attempt failed:', toast);
    address = candidate;
  }
}
if (!joined) throw new Error('Guest could not join the LAN lobby');
await guest.waitForSelector('.waiting-panel');
await guest.waitForTimeout(500);
await shot(guest, 'lan-guest-lobby-desktop');
await host.waitForFunction(() => [...document.querySelectorAll('.seat-card .seat-name-row strong')].some((el) => el.textContent?.includes('Кент')), null, { timeout: 7000 });
await shot(host, 'lan-host-lobby-with-guest-desktop');

// Host adds a bot and starts via the real host UI. The guest should get the table automatically.
await host.getByRole('button', { name: /Добавить бота: Серёга/ }).click();
await guest.waitForSelector('.seat-card .seat-name-row strong:has-text("Серёга")', { timeout: 5000 }).catch(() => log('guest did not see bot name via :has-text, checking text...'));
await host.locator('.start-panel .start-btn').click();
await host.waitForSelector('.durak-screen', { timeout: 10000 });
await guest.waitForSelector('.durak-screen', { timeout: 10000 });
await host.waitForTimeout(500);
await guest.waitForTimeout(300);
await shot(host, 'lan-host-durak-desktop');
await shot(guest, 'lan-guest-durak-desktop');
log('after start host pill:', await host.locator('.turn-pill').textContent(), '| guest pill:', await guest.locator('.turn-pill').textContent());

const isMine = async (page) => (await page.locator('.turn-pill.mine').count()) > 0 && await page.locator('.turn-pill.mine').first().isVisible();
const isResult = async (page) => (await page.locator('.result-overlay').count()) > 0 && await page.locator('.result-overlay').first().isVisible();

async function durakStep(page) {
  if (await page.locator('.pair-target-btn').count()) {
    await page.locator('.pair-target-btn').first().click({ force: true });
    await page.waitForTimeout(450);
    return 'defended';
  }
  const take = page.locator('.action-buttons .action-btn', { hasText: 'Забрать' });
  if (await take.count()) {
    await take.click({ force: true });
    await page.waitForTimeout(150);
    if (await page.locator('.take-modal').count()) await page.locator('.take-modal .btn-danger').click({ force: true });
    await page.waitForTimeout(450);
    return 'took';
  }
  const attack = page.locator('.action-buttons .action-btn', { hasText: 'Ходить' });
  const toss = page.locator('.action-buttons .action-btn', { hasText: 'Подкинуть' });
  const cards = page.locator('.hand .playing-card');
  const n = await cards.count();
  if (await attack.count()) {
    for (let i = 0; i < n; i++) {
      await cards.nth(i).click({ force: true });
      await page.waitForTimeout(70);
      if (!(await attack.isDisabled())) {
        await attack.click({ force: true });
        await page.waitForTimeout(550);
        return 'attacked';
      }
    }
  }
  if (await toss.count()) {
    for (let i = 0; i < n; i++) {
      await cards.nth(i).click({ force: true });
      await page.waitForTimeout(70);
      if (!(await toss.isDisabled())) {
        await toss.click({ force: true });
        await page.waitForTimeout(550);
        return 'tossed';
      }
    }
  }
  const pass = page.locator('.action-buttons .action-btn', { hasText: 'Бито' });
  if (await pass.count()) {
    await pass.click({ force: true });
    await page.waitForTimeout(500);
    return 'passed';
  }
  return 'none';
}

const acted = { host: 0, guest: 0 };
for (let i = 0; i < 28 && acted.host + acted.guest < 8; i++) {
  if (await isResult(host)) break;
  for (const [label, page] of [['host', host], ['guest', guest]]) {
    if (await isMine(page)) {
      const outcome = await durakStep(page);
      acted[label] += 1;
      log('LAN action', i, label, outcome, '| pill now:', (await page.locator('.turn-pill').textContent()).trim());
      break;
    }
  }
  await host.waitForTimeout(220);
}
log('LAN actions by side', acted);
await host.waitForTimeout(400);
await shot(host, 'lan-host-durak-progress-desktop');
await shot(guest, 'lan-guest-durak-progress-desktop');
await guest.setViewportSize({ width: 390, height: 844 });
await shot(guest, 'lan-guest-durak-progress-mobile');
log('guest mobile overflow', await guest.evaluate(() => ({ sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth, sh: document.documentElement.scrollHeight, ch: document.documentElement.clientHeight })));
await guest.setViewportSize({ width: 1360, height: 860 });

// Host closes the table: guests should be returned to the menu with a message.
if (await isResult(host)) {
  log('result overlay visible; leaving via modal');
  await host.locator('.result-exit').click();
} else {
  await host.locator('.top-btn.exit-btn').click();
  await host.waitForSelector('#leave-game-title');
  await host.locator('.leave-modal .btn-danger').click();
}
await host.waitForSelector('.menu-screen', { timeout: 7000 });
await guest.waitForSelector('.menu-screen', { timeout: 7000 });
log('host closed table; guest returned to menu:', await guest.locator('.toast-text').textContent().catch(() => 'no toast'));
await shot(host, 'lan-host-after-close-menu.png').catch(() => {});

console.log('ERRORS', errors.length, errors.slice(0, 8));
await edge.close();
await cdp.close();
