<script lang="ts">
  import Icon from './Icon.svelte';
  import { app } from '../state.svelte';
  import { TABLE_IMAGES, TABLE_NAMES, type TableName, type TableTheme } from '../tables';
  import type { LocaleMode } from '../i18n';
  import { playSound } from '../sound';

  const ru = {
    kicker: 'Под себя',
    title: 'Настройки',
    close: 'Закрыть',
    language: 'Язык',
    auto: 'Авто',
    autoHint: 'по системе',
    english: 'English',
    russian: 'Русский',
    table: 'Стол',
    tables: { random: 'Случайный', windowsill: 'Подоконник', stairs: 'Ступеньки', floor: 'Пол', green: 'Зелёное сукно' },
    randomHint: 'Только фото-столы',
    greenHint: 'Только вручную',
    uiScale: 'Масштаб интерфейса',
    uiScaleHint: 'Текст, меню, кнопки, реплики. 80–140%',
    cardScale: 'Масштаб игровых карт',
    cardScaleHint: 'Только карты: рука, стол, колода. 80–150%',
    banter: 'Трёп ботов',
    banterHint: 'Короткий дворовый базар с жаргоном и матерком. Можно выключить.',
    music: 'Музыка меню',
    musicHint: 'Night Window · mossycairn85',
    musicVolume: 'Громкость музыки',
    sound: 'Звуки интерфейса',
    soundHint: 'Клики, карты, фишки, фарт',
    rules: 'Правила игры',
    done: 'Готово',
    reset: 'Сбросить',
    on: 'Вкл',
    off: 'Выкл',
  };
  const en = {
    kicker: 'Make it yours',
    title: 'Settings',
    close: 'Close',
    language: 'Language',
    auto: 'Auto',
    autoHint: 'system',
    english: 'English',
    russian: 'Русский',
    table: 'Table',
    tables: { random: 'Random', windowsill: 'Windowsill', stairs: 'Stairs', floor: 'Floor', green: 'Green baize' },
    randomHint: 'Photo tables only',
    greenHint: 'Manual only',
    uiScale: 'Interface scale',
    uiScaleHint: 'Text, menus, buttons, bubbles. 80–140%',
    cardScale: 'Card scale',
    cardScaleHint: 'Cards only: hand, table, deck. 80–150%',
    banter: 'Bot banter',
    banterHint: 'Short yard talk with slang and strong language. Can be turned off.',
    music: 'Menu music',
    musicHint: 'Night Window · mossycairn85',
    musicVolume: 'Music volume',
    sound: 'Interface sounds',
    soundHint: 'Clicks, cards, chips, luck',
    rules: 'Game rules',
    done: 'Done',
    reset: 'Reset',
    on: 'On',
    off: 'Off',
  };
  const S = $derived(app.language === 'ru' ? ru : en);
  const languages: { id: LocaleMode; label: string }[] = [
    { id: 'auto', label: '' },
    { id: 'en', label: 'English' },
    { id: 'ru', label: 'Русский' },
  ];
  const tableOrder: TableTheme[] = ['random', ...TABLE_NAMES];

  function close() {
    app.closeSettings();
    playSound('click');
  }

  function openRules() {
    app.closeSettings();
    app.openRules('durak');
  }

  function pickLanguage(mode: LocaleMode) {
    app.setLocaleMode(mode);
    playSound('click');
  }

  function pickTable(theme: TableTheme) {
    app.setTableTheme(theme);
    playSound('select');
  }

  function inputNumber(event: Event) {
    return Number((event.currentTarget as HTMLInputElement).value);
  }

  function resetScales() {
    app.setUiScale(100);
    app.setCardScale(100);
    playSound('select');
  }

  function thumb(theme: TableTheme): string {
    if (theme === 'random') return TABLE_IMAGES.windowsill;
    return TABLE_IMAGES[theme as TableName];
  }
</script>

<svelte:window onkeydown={(event) => { if (event.key === 'Escape' && app.settingsOpen) close(); }} />

{#if app.settingsOpen}
  <div class="overlay settings-overlay" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) close(); }}>
    <div class="modal-card settings-card" role="dialog" aria-modal="true" aria-labelledby="settings-title">
      <div class="modal-head settings-head">
        <div>
          <div class="eyebrow">{S.kicker}</div>
          <h2 class="modal-title" id="settings-title">{S.title}</h2>
        </div>
        <button class="modal-close" type="button" onclick={close} aria-label={S.close}>
          <Icon name="close" size={19} />
        </button>
      </div>

      <div class="settings-body">
        <section class="setting-section">
          <div class="setting-heading"><Icon name="globe" size={17} /><span>{S.language}</span></div>
          <div class="lang-seg" role="group" aria-label={S.language}>
            {#each languages as item}
              <button
                type="button"
                class="lang-btn"
                class:active={app.localeMode === item.id}
                aria-pressed={app.localeMode === item.id}
                onclick={() => pickLanguage(item.id)}
              >
                <b>{item.id === 'auto' ? S.auto : item.label}</b>
                {#if item.id === 'auto'}<small>{S.autoHint}</small>{/if}
              </button>
            {/each}
          </div>
        </section>

        <section class="setting-section">
          <div class="setting-heading"><Icon name="image" size={17} /><span>{S.table}</span></div>
          <div class="table-choice" role="group" aria-label={S.table}>
            {#each tableOrder as theme}
              <button
                type="button"
                class="table-tile"
                class:active={app.tableTheme === theme}
                aria-pressed={app.tableTheme === theme}
                onclick={() => pickTable(theme)}
              >
                <span class="table-thumb" style={`background-image:url(${thumb(theme)})`}>
                  {#if theme === 'random'}<span class="thumb-query">?</span>{/if}
                  {#if app.tableTheme === theme}<span class="thumb-check"><Icon name="check" size={13} /></span>{/if}
                </span>
                <span class="table-label"><b>{S.tables[theme]}</b>{#if theme === 'random'}<small>{S.randomHint}</small>{:else if theme === 'green'}<small>{S.greenHint}</small>{/if}</span>
              </button>
            {/each}
          </div>
        </section>

        <section class="setting-section scale-section">
          <div class="scale-row">
            <div class="scale-copy">
              <div class="setting-heading"><Icon name="settings" size={17} /><span>{S.uiScale}</span></div>
              <small>{S.uiScaleHint}</small>
            </div>
            <b class="scale-value">{app.uiScale}<span>%</span></b>
          </div>
          <input
            class="scale-slider"
            type="range"
            min="80"
            max="140"
            step="5"
            value={app.uiScale}
            oninput={(e) => app.setUiScale(inputNumber(e))}
            aria-label={S.uiScale}
            style={`--fill:${((app.uiScale - 80) / 60) * 100}%`}
          />
        </section>

        <section class="setting-section scale-section">
          <div class="scale-row">
            <div class="scale-copy">
              <div class="setting-heading"><Icon name="cards" size={17} /><span>{S.cardScale}</span></div>
              <small>{S.cardScaleHint}</small>
            </div>
            <b class="scale-value">{app.cardScale}<span>%</span></b>
          </div>
          <input
            class="scale-slider"
            type="range"
            min="80"
            max="150"
            step="5"
            value={app.cardScale}
            oninput={(e) => app.setCardScale(inputNumber(e))}
            aria-label={S.cardScale}
            style={`--fill:${((app.cardScale - 80) / 70) * 100}%`}
          />
        </section>

        <section class="setting-row">
          <div>
            <strong><Icon name="message" size={16} /> {S.banter}</strong>
            <small>{S.banterHint}</small>
          </div>
          <button
            type="button"
            class="settings-switch"
            class:on={app.botBanterEnabled}
            role="switch"
            aria-checked={app.botBanterEnabled}
            aria-label={S.banter}
            onclick={() => { app.setBotBanterEnabled(!app.botBanterEnabled); playSound('select'); }}
          ><span></span></button>
        </section>

        <section class="setting-row music-row">
          <div>
            <strong><Icon name="music" size={16} /> {S.music}</strong>
            <small>{S.musicHint}</small>
          </div>
          <button
            type="button"
            class="settings-switch"
            class:on={app.musicEnabled}
            role="switch"
            aria-checked={app.musicEnabled}
            aria-label={S.music}
            onclick={() => { app.setMusicEnabled(!app.musicEnabled); playSound('select'); }}
          ><span></span></button>
        </section>
        <div class="sub-slider" class:disabled={!app.musicEnabled}>
          <div class="sub-slider-head"><span>{S.musicVolume}</span><b>{app.musicVolume}%</b></div>
          <input
            class="scale-slider"
            type="range"
            min="0"
            max="100"
            step="5"
            value={app.musicVolume}
            disabled={!app.musicEnabled}
            oninput={(e) => app.setMusicVolume(inputNumber(e))}
            aria-label={S.musicVolume}
            style={`--fill:${app.musicVolume}%`}
          />
        </div>

        <section class="setting-row">
          <div>
            <strong><Icon name="volume" size={16} /> {S.sound}</strong>
            <small>{S.soundHint}</small>
          </div>
          <button
            type="button"
            class="settings-switch"
            class:on={app.soundOn}
            role="switch"
            aria-checked={app.soundOn}
            aria-label={S.sound}
            onclick={() => app.toggleSound()}
          ><span></span></button>
        </section>
      </div>

      <div class="settings-footer">
        <button class="btn btn-ghost btn-sm" type="button" onclick={resetScales}><Icon name="refresh" size={15} /> {S.reset} · 100%</button>
        <div class="settings-footer-right">
          <button class="btn btn-secondary btn-sm" type="button" onclick={openRules}><Icon name="cards" size={16} /> {S.rules}</button>
          <button class="btn btn-primary btn-sm" type="button" onclick={close}><Icon name="check" size={16} /> {S.done}</button>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .settings-overlay { z-index: 130; }
  .settings-card {
    width: min(660px, 100%);
    max-height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    padding: 24px 26px 0;
  }
  .settings-head { flex: 0 0 auto; margin-bottom: 15px; }
  .settings-body { flex: 1; min-height: 0; overflow-y: auto; padding: 1px 5px 12px 1px; display: flex; flex-direction: column; gap: 15px; }
  .setting-section { display: flex; flex-direction: column; gap: 8px; }
  .setting-heading { display: flex; align-items: center; gap: 7px; color: var(--cream-soft); font-family: var(--font-label); font-size: 12px; font-weight: 600; letter-spacing: 0.11em; text-transform: uppercase; line-height: 1.2; }
  .setting-heading :global(svg) { color: var(--amber); opacity: 0.86; }
  .lang-seg { display: grid; grid-template-columns: repeat(3, 1fr); gap: 5px; padding: 4px; border: 1px solid rgba(244, 223, 189, 0.09); border-radius: 11px; background: rgba(4, 8, 6, 0.42); }
  .lang-btn { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 1px; min-height: 41px; padding: 3px 5px; border: 1px solid transparent; border-radius: 8px; background: transparent; color: #a7a092; font-family: var(--font-label); font-size: 12.5px; font-weight: 500; letter-spacing: 0.03em; transition: background 0.16s ease, color 0.16s ease, border-color 0.16s ease; }
  .lang-btn b { font-weight: 500; line-height: 1.15; }
  .lang-btn small { color: #7e796c; font-family: var(--font-body); font-size: 9px; font-weight: 500; line-height: 1.2; }
  .lang-btn:hover { color: var(--cream); background: rgba(255, 255, 255, 0.045); }
  .lang-btn.active { color: #1b140b; background: linear-gradient(180deg, #f0b563, #dc9942); border-color: rgba(255, 221, 163, 0.8); font-weight: 700; box-shadow: 0 5px 14px rgba(208, 129, 43, 0.2), inset 0 1px 0 rgba(255, 255, 255, 0.3); }
  .lang-btn.active b { font-weight: 700; }
  .lang-btn.active small { color: #4c3319; }

  .table-choice { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 6px; }
  .table-tile { display: flex; flex-direction: column; gap: 5px; min-width: 0; padding: 5px; border: 1px solid rgba(244, 223, 189, 0.12); border-radius: 10px; background: rgba(5, 9, 7, 0.35); color: var(--cream-soft); text-align: left; transition: border-color 0.16s ease, background 0.16s ease, transform 0.16s ease; }
  .table-tile:hover { transform: translateY(-2px); border-color: rgba(255, 208, 140, 0.42); background: rgba(25, 31, 25, 0.7); }
  .table-tile.active { border-color: rgba(255, 203, 130, 0.72); background: linear-gradient(180deg, rgba(84, 60, 33, 0.55), rgba(30, 24, 16, 0.6)); box-shadow: 0 0 0 1px rgba(231, 165, 77, 0.1); }
  .table-thumb { position: relative; display: block; width: 100%; aspect-ratio: 16 / 9; border-radius: 6px; background-color: #1d2620; background-position: center; background-size: cover; box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.08), inset 0 -14px 18px rgba(0, 0, 0, 0.2); overflow: hidden; }
  .table-tile[aria-pressed='true'] .table-thumb { box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.12), 0 0 0 1px rgba(231, 165, 77, 0.4); }
  .thumb-query { position: absolute; inset: 0; display: grid; place-items: center; color: #ffe1af; font-family: var(--font-display); font-size: 22px; background: rgba(8, 13, 10, 0.42); text-shadow: 0 2px 8px rgba(0, 0, 0, 0.7); }
  .thumb-check { position: absolute; right: 4px; top: 4px; display: grid; place-items: center; width: 19px; height: 19px; border-radius: 50%; background: var(--amber); color: #211509; box-shadow: 0 2px 6px rgba(0, 0, 0, 0.4); }
  .table-label { display: flex; flex-direction: column; gap: 1px; padding: 1px 2px 2px; min-width: 0; }
  .table-label b { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: #e9dcc8; font-family: var(--font-label); font-size: 11.5px; font-weight: 600; letter-spacing: 0.025em; line-height: 1.2; }
  .table-label small { color: #918a7c; font-size: 8.5px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  .scale-section { padding: 11px 12px 8px; border: 1px solid rgba(244, 223, 189, 0.085); border-radius: 10px; background: rgba(5, 9, 7, 0.25); }
  .scale-row { display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; }
  .scale-copy { display: flex; flex-direction: column; gap: 3px; min-width: 0; }
  .scale-copy small { color: #908a7d; font-size: 10.5px; line-height: 1.35; }
  .scale-value { flex: 0 0 auto; color: var(--amber-light); font-family: var(--font-display); font-size: 24px; font-weight: 400; line-height: 1; text-shadow: 0 0 18px rgba(231, 165, 77, 0.2); white-space: nowrap; }
  .scale-value span { margin-left: 1px; font-family: var(--font-label); font-size: 13px; opacity: 0.7; }
  .scale-slider { --fill: 50%; -webkit-appearance: none; appearance: none; display: block; width: 100%; height: 23px; margin: 3px 0 0; background: transparent; cursor: pointer; }
  .scale-slider:disabled { opacity: 0.35; cursor: not-allowed; }
  .scale-slider::-webkit-slider-runnable-track { height: 4px; border-radius: 99px; background: linear-gradient(90deg, var(--amber) 0%, var(--amber) var(--fill), rgba(244, 223, 189, 0.16) var(--fill), rgba(244, 223, 189, 0.16) 100%); }
  .scale-slider::-webkit-slider-thumb { -webkit-appearance: none; appearance: none; width: 18px; height: 18px; margin-top: -7px; border: 2px solid #24180c; border-radius: 50%; background: radial-gradient(circle at 35% 30%, #fff1d1, #e9a950 72%); box-shadow: 0 2px 7px rgba(0, 0, 0, 0.5), 0 0 0 3px rgba(231, 165, 77, 0.16); }
  .scale-slider::-moz-range-track { height: 4px; border-radius: 99px; background: rgba(244, 223, 189, 0.16); }
  .scale-slider::-moz-range-progress { height: 4px; border-radius: 99px; background: var(--amber); }
  .scale-slider::-moz-range-thumb { width: 16px; height: 16px; border: 2px solid #24180c; border-radius: 50%; background: #e9a950; }

  .setting-row { display: flex; align-items: center; justify-content: space-between; gap: 14px; padding: 10px 12px; border: 1px solid rgba(244, 223, 189, 0.085); border-radius: 10px; background: rgba(5, 9, 7, 0.25); }
  .setting-row strong { display: flex; align-items: center; gap: 6px; color: var(--cream-soft); font-family: var(--font-label); font-size: 12px; font-weight: 600; letter-spacing: 0.085em; text-transform: uppercase; line-height: 1.25; }
  .setting-row strong :global(svg) { color: var(--amber); opacity: 0.86; }
  .setting-row small { display: block; margin-top: 3px; color: #8e887a; font-size: 10.5px; line-height: 1.4; }
  .settings-switch { position: relative; flex: 0 0 auto; width: 46px; height: 26px; padding: 0; border: 1px solid rgba(244, 223, 189, 0.2); border-radius: 99px; background: rgba(5, 8, 7, 0.82); transition: background 0.18s ease, border-color 0.18s ease; }
  .settings-switch span { position: absolute; top: 3px; left: 3px; width: 18px; height: 18px; border-radius: 50%; background: #a7a08f; box-shadow: 0 2px 5px rgba(0, 0, 0, 0.4); transition: transform 0.18s cubic-bezier(0.2, 0.8, 0.2, 1), background 0.18s ease; }
  .settings-switch.on { border-color: rgba(255, 203, 130, 0.75); background: linear-gradient(180deg, #bc8138, #96703c); }
  .settings-switch.on span { transform: translateX(20px); background: #fff1d5; }
  .sub-slider { margin: -6px 3px 0; padding: 0 10px 5px; transition: opacity 0.18s ease; }
  .sub-slider.disabled { opacity: 0.5; }
  .sub-slider-head { display: flex; justify-content: space-between; align-items: baseline; color: #9d9688; font-family: var(--font-label); font-size: 10px; font-weight: 500; letter-spacing: 0.06em; text-transform: uppercase; }
  .sub-slider-head b { color: #e1bd84; font-size: 11.5px; font-weight: 600; }

  .settings-footer { flex: 0 0 auto; display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 12px 0 14px; border-top: 1px solid rgba(244, 223, 189, 0.09); }
  .settings-footer-right { display: flex; align-items: center; gap: 7px; }
  .settings-footer .btn { min-height: 38px; }
  .settings-footer > .btn { color: #908a7c; font-size: 10px; padding-left: 0; }
  .settings-footer > .btn:hover { color: var(--cream-soft) !important; }

  @media (max-width: 640px) {
    .settings-overlay { padding: 8px; align-items: flex-end; }
    .settings-card { width: 100%; max-height: 100%; padding: 19px 14px 0; border-radius: 20px; }
    .settings-head { margin-bottom: 11px; }
    .settings-body { gap: 12px; padding-right: 1px; }
    .table-choice { grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 6px; }
    .table-thumb { aspect-ratio: 16 / 7; }
    .table-label { flex-direction: row; align-items: baseline; gap: 5px; }
    .table-label small { font-size: 8px; }
    .lang-btn { min-height: 39px; font-size: 11.5px; }
    .scale-copy small { font-size: 10px; }
    .scale-value { font-size: 22px; }
    .setting-row { padding: 9px 10px; }
    .setting-row strong { font-size: 11px; }
    .settings-footer { flex-wrap: wrap; padding-bottom: calc(10px + var(--safe-bottom)); }
    .settings-footer > .btn { order: 2; }
    .settings-footer-right { width: 100%; order: 1; }
    .settings-footer-right .btn { flex: 1; }
    .sub-slider { margin-top: -7px; }
  }
</style>
