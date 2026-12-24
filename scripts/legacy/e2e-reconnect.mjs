import { chromium } from 'playwright-core';
import fs from 'node:fs';

fs.mkdirSync('artifacts', { recursive: true });
const log = (...a) => console.log(...a);
const cdp = await chromium.connectOverCDP('http://127.0.0.1:9222');
const host = cdp.contexts().flatMap((c) => c.pages())[0];
const errors = [];
host.on('console', (m) => { if (m.type() === 'error') { errors.push('host: ' + m.text()); console.log('HOST ERROR', m.text()); } });
host.on('pageerror', (e) => { errors.push('host: ' + e.message); console.log('HOST PAGEERROR', e.message); });
await host.setViewportSize({ width: 1360, height: 860 });
await host.waitForSelector('.menu-screen');

const edge = await chromium.launch({ executablePath: 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', headless: true, args: ['--no-sandbox'] });
const ctx = await edge.newContext({ viewport: { width: 1360, height: 860 } });
await ctx.addInitScript(() => {
  const Native = window.WebSocket;
  window.__padikSockets = [];
  window.WebSocket = class extends Native {
    constructor(...args) {
      super(...args);
      window.__padikSockets.push(this);
    }
  };
});
const guest = await ctx.newPage();
guest.on('console', (m) => { if (m.type() === 'error') { errors.push('guest: ' + m.text()); console.log('GUEST ERROR', m.text()); } });
guest.on('pageerror', (e) => { errors.push('guest: ' + e.message); console.log('GUEST PAGEERROR', e.message); });
await guest.goto('http://127.0.0.1:4173/', { waitUntil: 'domcontentloaded' });
await guest.waitForSelector('.menu-screen');

await host.getByRole('button', { name: /По сети/ }).click();
await host.waitForSelector('.picker-screen');
await host.getByRole('button', { name: /Открыть стол/ }).click();
await host.waitForSelector('.address-box code', { timeout: 10000 });
const address = (await host.locator('.address-box code').textContent()).trim();
log('host address', address);
await guest.getByRole('button', { name: /По сети/ }).click();
await guest.waitForSelector('.picker-screen');
await guest.locator('.net-tab', { hasText: 'Подключиться' }).click();
await guest.fill('#join-address', address);
await guest.fill('#join-name', 'Кент');
await guest.getByRole('button', { name: /Подключиться/ }).last().click();
await guest.waitForSelector('.lobby-screen', { timeout: 8000 });
await host.getByRole('button', { name: /Добавить бота: Мастер/ }).click();
await host.locator('.start-panel .start-btn').click();
await host.waitForSelector('.durak-screen', { timeout: 10000 });
await guest.waitForSelector('.durak-screen', { timeout: 10000 });
await guest.waitForTimeout(500);

const before = await guest.locator('.hand .playing-card').count();
const beforePill = (await guest.locator('.turn-pill').textContent()).trim();
log('before drop: guest hand', before, 'pill', beforePill, 'sockets', await guest.evaluate(() => window.__padikSockets?.length ?? 0));

// Simulate a real network outage: take the guest offline, then abort its live socket.
await ctx.setOffline(true);
await guest.evaluate(() => window.__padikSockets[window.__padikSockets.length - 1].close());
await guest.waitForSelector('.reconnect-banner', { timeout: 5000 });
log('guest reconnecting banner shown');
const hostSawAway = await host.locator('.opponent.away', { hasText: 'Кент' }).waitFor({ timeout: 5000 }).then(() => true).catch(() => false);
log('host saw guest offline:', hostSawAway);
await guest.waitForTimeout(1900);
await ctx.setOffline(false);
await guest.waitForSelector('.reconnect-banner', { state: 'detached', timeout: 12000 });
await guest.waitForSelector('.durak-screen', { timeout: 8000 });
await guest.waitForTimeout(700);
const after = await guest.locator('.hand .playing-card').count();
const afterPill = (await guest.locator('.turn-pill').textContent()).trim();
log('after reconnect: guest hand', after, 'pill', afterPill, 'sockets', await guest.evaluate(() => window.__padikSockets?.length ?? 0));
const hostSeesConnected = await host.locator('.opponent.away', { hasText: 'Кент' }).count() === 0;
log('host sees guest connected again:', hostSeesConnected);
await guest.screenshot({ path: 'artifacts/reconnect-guest-mobile.png' }).catch(() => {});
await guest.setViewportSize({ width: 390, height: 844 });
await guest.waitForTimeout(250);
await guest.screenshot({ path: 'artifacts/reconnect-guest-mobile.png' });
await guest.setViewportSize({ width: 1360, height: 860 });

// Clean up through the host UI.
await host.locator('.top-btn.exit-btn').click();
await host.waitForSelector('#leave-game-title');
await host.locator('.leave-modal .btn-danger').click();
await host.waitForSelector('.menu-screen', { timeout: 7000 });
await guest.waitForSelector('.menu-screen', { timeout: 8000 });
log('guest returned to menu:', await guest.locator('.toast-text').textContent().catch(() => ''));
console.log('RECONNECT RESULT', { handPreserved: before === after, hostSawAway, hostSeesConnected, errors: errors.length });
console.log('ERRORS', errors.slice(0, 6));
await edge.close();
await cdp.close();
