import { chromium } from 'playwright-core';
import fs from 'node:fs';

fs.mkdirSync('artifacts', { recursive: true });
const edgePath = 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe';
const log = (...a) => console.log(...a);
const shot = async (page, name) => { await page.waitForTimeout(250); await page.screenshot({ path: `artifacts/${name}.png` }); log('shot', name); };

const cdp = await chromium.connectOverCDP('http://127.0.0.1:9222');
const host = cdp.contexts().flatMap((c) => c.pages()).find((p) => p.url().includes('5173'));
const errors = [];
const watch = (page, label) => {
  page.on('console', (m) => { if (m.type() === 'error') { errors.push(`${label}: ${m.text()}`); console.log(`${label} CONSOLE ERROR`, m.text()); } });
  page.on('pageerror', (e) => { errors.push(`${label}: ${e.message}`); console.log(`${label} PAGE ERROR`, e.message); });
};
watch(host, 'host');
await host.setViewportSize({ width: 1360, height: 860 });
await host.goto('http://localhost:5173/', { waitUntil: 'domcontentloaded' });
await host.waitForSelector('.menu-screen');

const edge = await chromium.launch({ executablePath: edgePath, headless: true, args: ['--no-sandbox', '--disable-dev-shm-usage'] });
const guest = await (await edge.newContext({ viewport: { width: 1360, height: 860 } })).newPage();
watch(guest, 'guest');
await guest.goto('http://localhost:5173/', { waitUntil: 'domcontentloaded' });
await guest.waitForSelector('.menu-screen');

await host.getByRole('button', { name: /По сети/ }).click();
await host.waitForSelector('.picker-screen');
await host.locator('.game-tile.poker').click();
await host.getByRole('button', { name: /Открыть стол/ }).click();
await host.waitForSelector('.network-panel .address-box code', { timeout: 10000 });
const address = (await host.locator('.network-panel .address-box code').textContent()).trim();
log('host poker address', address);

await guest.getByRole('button', { name: /По сети/ }).click();
await guest.waitForSelector('.picker-screen');
await guest.locator('.net-tab', { hasText: 'Подключиться' }).click();
await guest.fill('#join-address', address);
await guest.fill('#join-name', 'Кент');
await guest.getByRole('button', { name: /Подключиться/ }).last().click();
await guest.waitForSelector('.lobby-screen', { timeout: 8000 });
await host.waitForFunction(() => [...document.querySelectorAll('.seat-name-row strong')].some((el) => el.textContent?.includes('Кент')), null, { timeout: 6000 });
await shot(host, 'lan-poker-host-lobby-desktop');
await shot(guest, 'lan-poker-guest-lobby-desktop');

await host.locator('.start-panel .start-btn').click();
await host.waitForSelector('.poker-screen', { timeout: 10000 });
await guest.waitForSelector('.poker-screen', { timeout: 10000 });
await host.waitForTimeout(700);
await guest.waitForTimeout(300);
log('poker start host:', (await host.locator('.turn-pill').textContent()).trim(), '| guest:', (await guest.locator('.turn-pill').textContent()).trim());
await shot(host, 'lan-poker-host-start-desktop');
await shot(guest, 'lan-poker-guest-start-desktop');
await guest.setViewportSize({ width: 390, height: 844 });
await shot(guest, 'lan-poker-guest-start-mobile');
await guest.setViewportSize({ width: 1360, height: 860 });

const visible = async (page, sel) => (await page.locator(sel).count()) > 0 && await page.locator(sel).first().isVisible();
const acted = { host: 0, guest: 0 };
let hands = 0;
for (let i = 0; i < 40 && acted.host + acted.guest < 6; i++) {
  if (await visible(host, '.result-overlay')) break;
  if (await visible(host, '.hand-over-bar')) {
    hands += 1;
    log('hand over; host starts next hand', hands);
    await shot(host, `lan-poker-handover-${hands}-desktop`);
    await host.locator('.hand-over-actions .btn-primary').click();
    await host.waitForTimeout(650);
    continue;
  }
  for (const [label, page] of [['host', host], ['guest', guest]]) {
    if (await visible(page, '.turn-pill.mine')) {
      const btn = page.locator('.poker-action-row .action-btn:not(.fold-btn):not(.raise-btn)');
      if (await btn.count()) {
        const labelText = (await btn.first().textContent()).trim();
        const street = (await page.locator('.table-street').textContent()).trim().replace(/\s+/g, ' ');
        await btn.first().click();
        await page.waitForTimeout(650);
        acted[label] += 1;
        log('poker LAN action', label, labelText, '|', street);
      }
      break;
    }
  }
  await host.waitForTimeout(220);
}
log('poker LAN acted', acted, 'hands', hands);
await shot(host, 'lan-poker-host-progress-desktop');
await shot(guest, 'lan-poker-guest-progress-desktop');
await guest.setViewportSize({ width: 390, height: 844 });
await shot(guest, 'lan-poker-guest-progress-mobile');
log('guest mobile overflow', await guest.evaluate(() => ({ sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth, sh: document.documentElement.scrollHeight, ch: document.documentElement.clientHeight })));
await guest.setViewportSize({ width: 1360, height: 860 });

if (await visible(host, '.result-overlay')) {
  await host.locator('.result-exit').click();
} else {
  await host.locator('.top-btn.exit-btn').click();
  await host.waitForSelector('#leave-game-title');
  await host.locator('.leave-modal .btn-danger').click();
}
await host.waitForSelector('.menu-screen', { timeout: 7000 });
await guest.waitForSelector('.menu-screen', { timeout: 7000 });
log('guest after close:', await guest.locator('.toast-text').textContent().catch(() => 'no toast'));
console.log('ERRORS', errors.length, errors.slice(0, 8));
await edge.close();
await cdp.close();
