// Smoke E2E for Padik 1.0A. Requires `npm run tauri dev` with
// WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=9222 --remote-allow-origins=*'.
import { chromium } from 'playwright-core';

const results = [];
const check = (name, ok, detail = '') => {
  results.push({ name, ok: !!ok, detail });
  console.log(`${ok ? 'PASS' : 'FAIL'} ${name}${detail ? ' — ' + detail : ''}`);
};
const browser = await chromium.connectOverCDP('http://127.0.0.1:9222');
const page = browser.contexts().flatMap((c) => c.pages()).find((p) => p.url().includes('5173')) ?? browser.contexts()[0].pages()[0];
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
await page.setViewportSize({ width: 1360, height: 860 });
await page.evaluate(() => {
  localStorage.setItem('padik.settings.v1', JSON.stringify({ uiScale: 100, cardScale: 100, localeMode: 'ru', tableTheme: 'random', botBanterEnabled: true, musicEnabled: true, musicVolume: 55, soundOn: true }));
  localStorage.removeItem('padik.playerName');
  localStorage.removeItem('padik.profile.v1');
});
await page.reload({ waitUntil: 'domcontentloaded' });
await page.waitForSelector('.menu-screen');
await page.waitForTimeout(1000);
const audioState = () => page.evaluate(() => {
  const a = document.querySelector('audio');
  return a ? { paused: a.paused, volume: a.volume, loop: a.loop, duration: a.duration, current: a.currentTime } : null;
});
let audio = await audioState();
check('menu music is attached and looping', audio && audio.loop && audio.duration > 160, JSON.stringify(audio));
check('menu music is playing in the start menu', audio && !audio.paused && audio.volume > 0.05, JSON.stringify(audio));
check('Russian auto/selected UI', (await page.locator('.hero-title').innerText()) === 'ПАДИК');

await page.locator('.foot-profile').click();
await page.waitForSelector('.profile-card');
check('Statistics opens with the wallet and all 12 achievements', (await page.locator('.ach-card').count()) === 12 && (await page.locator('.wallet-main').innerText()).includes('0'));
await page.locator('.profile-foot .btn').click();
await page.waitForTimeout(220);

// About + donation modal.
await page.locator('.menu-foot .foot-link').first().click();
await page.waitForSelector('.about-card');
check('About item shows the developer INV.LVL and a short description', (await page.locator('.dev-copy strong').innerText()) === 'INV.LVL' && (await page.locator('.about-lead').innerText()).length > 60);
await page.locator('.about-actions .btn-primary').click();
await page.waitForTimeout(220);
const expectedWallets = ['bc1q2ka70s4vtmrskandqj8l4d6n3kdxyxa7kf3wf7', 'TUjY9p6oxKmeCQwNZwMfHqHdXuabaHpgT7'];
const wallets = await page.locator('.wallet-row code').allTextContents();
check('Support modal contains the exact BTC and USDT TRC-20 wallets', JSON.stringify(wallets) === JSON.stringify(expectedWallets), JSON.stringify(wallets));
await page.locator('.wallet-copy').nth(0).click();
await page.waitForTimeout(180);
const firstCopied = (await page.locator('.wallet-copy').nth(0).innerText()).includes('Скопировано');
await page.locator('.wallet-copy').nth(1).click();
await page.waitForTimeout(180);
const secondCopied = (await page.locator('.wallet-copy').nth(1).innerText()).includes('Скопировано');
check('One-click wallet copy confirms both addresses', firstCopied && secondCopied, `btc=${firstCopied}, usdt=${secondCopied}`);
await page.locator('.about-head .modal-close').last().click();
await page.waitForTimeout(220);

await page.locator('.top-icon').nth(1).click();
await page.waitForSelector('.settings-card');
check('settings has language, five tables, two scales, banter and music', await page.locator('.settings-card .lang-btn').count() === 3 && await page.locator('.settings-card .table-tile').count() === 5 && await page.locator('.settings-card .scale-slider').count() >= 3 && await page.locator('.settings-card .settings-switch').count() === 3);
const setRange = async (index, value) => {
  await page.locator('.settings-card .scale-slider').nth(index).evaluate((el, v) => { el.value = String(v); el.dispatchEvent(new Event('input', { bubbles: true })); }, value);
  await page.waitForTimeout(120);
};
await setRange(0, 140); await setRange(1, 150);
check('UI and card scales apply independently', await page.evaluate(() => getComputedStyle(document.querySelector('#app')).zoom === '1.4' && document.documentElement.style.getPropertyValue('--card-ratio') === '1.0714285714285714'));
await setRange(0, 100); await setRange(1, 100);
await page.locator('.lang-btn').nth(1).click();
await page.waitForTimeout(250);
check('English switch translates the interface', (await page.locator('#settings-title').innerText()) === 'Settings' && (await page.locator('.lang-btn').nth(1).getAttribute('aria-pressed')) === 'true');
await page.locator('.lang-btn').nth(2).click();
await page.waitForTimeout(250);
// Music switch off -> fade -> pause, on -> resumes.
await page.locator('.settings-switch').nth(1).click();
await page.waitForTimeout(1000);
audio = await audioState();
check('music switch stops menu music', audio && audio.paused, JSON.stringify(audio));
await page.locator('.settings-switch').nth(1).click();
await page.waitForTimeout(800);
audio = await audioState();
check('music switch resumes menu music', audio && !audio.paused && audio.volume > 0.05, JSON.stringify(audio));
await page.locator('.modal-close').first().click();
await page.waitForTimeout(250);

await page.locator('.hero-btn').first().click();
await page.waitForSelector('.picker-screen');
// Spider Solitaire: 104 cards, 10 columns, 50 in stock, deal/undo.
await page.locator('.solitaire-teaser').click();
await page.waitForSelector('.sol-screen');
await page.waitForTimeout(350);
check('Spider Solitaire uses the shared yard photo-table style, not a retro green table', await page.locator('.sol-screen .sol-table-photo').count() === 1 && /(windowsill|stairs|floor)/.test(await page.locator('.sol-screen .sol-table-photo').getAttribute('src') || '') && await page.locator('.sol-screen .sol-table-veil').count() === 1);
const solitaireStart = await page.evaluate(() => ({
  columns: document.querySelectorAll('.sol-column').length,
  tableau: document.querySelectorAll('.sol-column .sol-card').length,
  stock: (document.querySelector('.stock-badge')?.textContent || '').trim(),
}));
check('Spider Solitaire opens with 10 columns, 54 tableau cards and 50 in stock', solitaireStart.columns === 10 && solitaireStart.tableau === 54 && solitaireStart.stock === '50', JSON.stringify(solitaireStart));
await page.locator('.sol-stock-btn').click();
await page.waitForTimeout(300);
const afterDeal = await page.evaluate(() => ({
  stock: (document.querySelector('.stock-badge')?.textContent || '').trim(),
  moves: document.querySelector('.sol-counts')?.innerText || '',
  undoDisabled: document.querySelector('.sol-tool-group .winbtn:nth-child(2)')?.disabled,
}));
await page.locator('.sol-tool-group .winbtn:nth-child(2)').click();
await page.waitForTimeout(300);
const afterUndo = await page.evaluate(() => ({ stock: (document.querySelector('.stock-badge')?.textContent || '').trim(), undoDisabled: document.querySelector('.sol-tool-group .winbtn:nth-child(2)')?.disabled }));
check('Spider stock deal adds ten cards and Undo restores the deal', afterDeal.stock === '40' && afterDeal.undoDisabled === false && afterUndo.stock === '50' && afterUndo.undoDisabled === true, JSON.stringify({ afterDeal, afterUndo }));
await page.locator('.sol-back-btn').click();
await page.waitForSelector('.menu-screen');
await page.waitForTimeout(250);
await page.locator('.hero-btn').first().click();
await page.waitForSelector('.picker-screen');
await page.waitForTimeout(200);
await page.locator('.submit-btn').click();
await page.waitForSelector('.lobby-screen');
await page.locator('.bot-card').first().click();
await page.waitForTimeout(450);
await page.locator('.start-panel .start-btn').click();
await page.waitForSelector('.durak-screen');
await page.waitForTimeout(1200);
audio = await audioState();
check('music pauses/fades away outside the start menu', audio && audio.paused, JSON.stringify(audio));
check('new Durak table uses a photo, not green felt', await page.locator('.table-photo').count() === 1 && (await page.locator('.table-photo').getAttribute('src') || '').match(/(windowsill|stairs|floor)/));
const firstCardBox = await page.locator('.hand button').first().boundingBox();
check('hand cards are large enough to read suits', firstCardBox !== null && firstCardBox.width >= 90, JSON.stringify(firstCardBox));
const contextButtons = await page.locator('.ctx-btn').allTextContents();
check('no legacy action buttons in the live Durak table', !(await page.locator('.durak-screen button').allTextContents()).some((t) => /Ходить|Подкинуть|Покрыть|Перевести|Выбрать|Подтвердить/.test(t)));
check('only contextual Бито/Забрать action buttons exist', contextButtons.every((t) => /^(Бито|Забрать)$/i.test(t.trim())), JSON.stringify(contextButtons));
const before = await page.locator('.durak-screen').innerText();
const first = page.locator('.hand button').first();
if (await first.count()) {
  await first.click();
  await page.waitForTimeout(90);
  const immediate = (await page.locator('.hand-slot.shaking').count()) > 0 || (await page.locator('.pair-action').count()) > 0 || (await page.locator('.result-overlay').count()) > 0;
  await page.waitForTimeout(900);
  const changed = immediate || (await page.locator('.durak-screen').innerText()) !== before || await page.locator('.pair-action').count() > 0 || await page.locator('.result-overlay').count() > 0;
  check('clicking a hand card produces an immediate table response', changed);
}
await page.locator('.top-btn').first().click();
await page.waitForSelector('.settings-card');
check('settings are also reachable in-game', await page.locator('#settings-title').count() === 1);

// Narrow-screen bounds at default scale.
await page.locator('.modal-close').first().click();
await page.setViewportSize({ width: 390, height: 844 });
await page.waitForTimeout(550);
const bounds = await page.evaluate(() => {
  const r = (s) => { const e = document.querySelector(s); if (!e) return null; const b = e.getBoundingClientRect(); return { l: b.left, r: b.right, t: b.top, b: b.bottom }; };
  return { hand: r('.hand'), table: r('.table-zone'), dock: r('.durak-dock'), w: innerWidth, h: innerHeight, scrollW: document.documentElement.scrollWidth };
});
check('mobile Durak fits the viewport', bounds.scrollW <= bounds.w && bounds.table && bounds.table.t <= bounds.h && bounds.hand && bounds.hand.b <= bounds.h + 1 && bounds.dock && bounds.dock.b <= bounds.h + 1, JSON.stringify(bounds));
// A phone safe-area inset (status bar) must not let opponent labels cover the corner buttons.
await page.evaluate(() => document.documentElement.style.setProperty('--safe-top', '28px'));
await page.waitForTimeout(200);
const safeHit = await page.evaluate(() => {
  const buttons = [...document.querySelectorAll('.top-actions .top-btn')];
  return buttons.length === 2 && buttons.every((b) => { const r = b.getBoundingClientRect(); const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2); return !!hit?.closest('.top-btn'); });
});
check('mobile safe-area inset does not block the corner buttons', safeHit);
await page.locator('.top-actions .top-btn').first().click();
await page.waitForSelector('.settings-card');
check('mobile settings button opens the settings modal', await page.locator('#settings-title').count() === 1);
await page.locator('.modal-close').first().click();
await page.evaluate(() => document.documentElement.style.removeProperty('--safe-top'));
check('no page errors during the smoke flow', errors.length === 0, errors.slice(0, 3).join(' | '));
const failed = results.filter((r) => !r.ok);
console.log(`\n${results.length - failed.length}/${results.length} checks passed`);
await browser.close();
process.exit(failed.length ? 1 : 0);
