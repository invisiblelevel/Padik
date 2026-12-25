<script lang="ts">
  import { onDestroy } from 'svelte';
  import BrandMark from './BrandMark.svelte';
  import Icon from './Icon.svelte';
  import { app } from '../state.svelte';
  import { playSound } from '../sound';

  const BTC = 'bc1q2ka70s4vtmrskandqj8l4d6n3kdxyxa7kf3wf7';
  const USDT = 'TUjY9p6oxKmeCQwNZwMfHqHdXuabaHpgT7';

  const ru = {
    kicker: 'Знакомство',
    title: 'Об игре',
    version: 'версия 1.0.1A',
    lead: '«Падик» — два дворовых хита в одном приложении: подкидной дурак и техасский холдем. Без аккаунтов, рекламы и обязательного интернета: играй с ботами или собирай своих по Wi‑Fi.',
    facts: ['Офлайн и LAN', 'English / Русский', '3 стола · 3 уровня ботов'],
    developer: 'Разработчик',
    devNote: 'сделано с душой',
    devBio: 'Код, интерфейс, движок и вся подъездная атмосфера — его работа. Пиши, если найдёшь баг или захочешь новый стол.',
    support: 'Поддержать проект',
    rulesBtn: 'Правила игры',
    privacy: 'Без аккаунтов, рекламы и телеметрии. Позывной и настройки хранятся только на этом устройстве.',
    repo: 'GitHub',
    supportKicker: 'Скинуться на проект',
    supportTitle: 'Поддержать «Падик»',
    supportLeadTitle: 'Спасибо, что играешь!',
    supportLead: 'Игра бесплатная, без рекламы и подписок. Если она зашла — можешь скинуть на развитие: новые столы, тесты и бессонные ночи за кодом.',
    networkNote: 'Только BTC и USDT в сети TRC-20. Другие сети не используй — средства не дойдут.',
    btcAria: 'Скопировать BTC-кошелёк',
    usdtAria: 'Скопировать USDT TRC-20 кошелёк',
    copy: 'Копировать', copied: 'Скопировано',
    copyError: 'Не получилось скопировать. Выдели адрес и скопируй вручную.',
    thanks: 'Спасибо! — INV.LVL', back: 'Назад', close: 'Закрыть',
  };
  const en = {
    kicker: 'The story',
    title: 'About the game',
    version: 'version 1.0.1A',
    lead: 'Padik brings two yard classics together: podkidnoy Durak and Texas Hold’em. No accounts, no ads and no mandatory internet: play bots or gather your people over Wi‑Fi.',
    facts: ['Offline & LAN', 'English / Русский', '3 tables · 3 bot levels'],
    developer: 'Developer',
    devNote: 'made with care',
    devBio: 'Code, interface, engine and the whole stairwell atmosphere are crafted by INV.LVL. Reach out if you find a bug or fancy a new table.',
    support: 'Support the project',
    rulesBtn: 'Game rules',
    privacy: 'No accounts, ads or telemetry. Your nickname and settings stay on this device only.',
    repo: 'GitHub',
    supportKicker: 'Chip in',
    supportTitle: 'Support Padik',
    supportLeadTitle: 'Thanks for playing!',
    supportLead: 'The game is free, with no ads or subscriptions. If it clicks with you, you can chip in for new tables, testing and sleepless nights of coding.',
    networkNote: 'Only BTC and USDT on the TRC-20 network. Do not use other networks — the funds will not arrive.',
    btcAria: 'Copy BTC wallet',
    usdtAria: 'Copy USDT TRC-20 wallet',
    copy: 'Copy', copied: 'Copied',
    copyError: 'Could not copy. Select the address and copy it manually.',
    thanks: 'Thank you! — INV.LVL', back: 'Back', close: 'Close',
  };
  const S = $derived(app.language === 'ru' ? ru : en);
  let copied = $state<'btc' | 'usdt' | null>(null);
  let copiedTimer: ReturnType<typeof setTimeout> | null = null;

  function close() {
    app.closeAbout();
    playSound('click');
  }
  function go(view: 'about' | 'support') {
    app.setAboutView(view);
    copied = null;
  }
  function openRules() {
    app.closeAbout();
    app.openRules('durak');
    playSound('click');
  }
  async function copyWallet(address: string, which: 'btc' | 'usdt') {
    let ok = false;
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(address);
        ok = true;
      }
    } catch {
      ok = false;
    }
    if (!ok) {
      try {
        const area = document.createElement('textarea');
        area.value = address;
        area.style.position = 'fixed';
        area.style.opacity = '0';
        document.body.appendChild(area);
        area.select();
        ok = document.execCommand('copy');
        area.remove();
      } catch {
        ok = false;
      }
    }
    if (!ok) {
      app.showToast(S.copyError, 'error');
      return;
    }
    copied = which;
    playSound('click');
    if (copiedTimer) clearTimeout(copiedTimer);
    copiedTimer = setTimeout(() => {
      if (copied === which) copied = null;
    }, 1700);
  }
  onDestroy(() => {
    if (copiedTimer) clearTimeout(copiedTimer);
  });
</script>

<svelte:window onkeydown={(event) => { if (event.key === 'Escape' && app.aboutOpen) close(); }} />

{#if app.aboutOpen}
  <div class="overlay about-overlay" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) close(); }}>
    <div class="modal-card about-card" role="dialog" aria-modal="true" aria-labelledby="about-title">
      {#if app.aboutView === 'about'}
        <div class="modal-head about-head">
          <div>
            <div class="eyebrow">{S.kicker}</div>
            <h2 class="modal-title" id="about-title">{S.title}</h2>
          </div>
          <button class="modal-close" type="button" onclick={close} aria-label={S.close}><Icon name="close" size={19} /></button>
        </div>

        <div class="about-brand-row">
          <div class="about-brand"><BrandMark /></div>
          <span class="version-pill">PADIK · {S.version}</span>
        </div>
        <p class="about-lead">{S.lead}</p>
        <div class="about-facts">
          {#each S.facts as fact}<span><i></i>{fact}</span>{/each}
        </div>

        <div class="dev-card">
          <div class="dev-avatar" aria-hidden="true"><span>IL</span><i></i></div>
          <div class="dev-copy">
            <span class="dev-label">{S.developer}</span>
            <strong>INV.LVL</strong>
            <p>{S.devBio}</p>
          </div>
          <span class="dev-note"><Icon name="heart" size={12} /> {S.devNote}</span>
        </div>

        <div class="about-actions">
          <button class="btn btn-primary btn-block" type="button" onclick={() => go('support')}>
            <Icon name="heart" size={18} /> {S.support}
          </button>
          <button class="btn btn-secondary btn-block" type="button" onclick={openRules}>
            <Icon name="cards" size={18} /> {S.rulesBtn}
          </button>
        </div>

        <p class="about-privacy"><Icon name="lock" size={15} /><span>{S.privacy}</span></p>
        <div class="about-foot">
          <span>© 2026 INV.LVL</span>
          <span>{S.repo} · github.com/invisiblelevel/Padik</span>
        </div>
      {:else}
        <div class="modal-head about-head">
          <div>
            <div class="eyebrow">{S.supportKicker}</div>
            <h2 class="modal-title" id="about-title">{S.supportTitle}</h2>
          </div>
          <div class="about-head-actions">
            <button class="modal-close" type="button" onclick={() => go('about')} aria-label={S.back}><Icon name="arrow-left" size={19} /></button>
            <button class="modal-close" type="button" onclick={close} aria-label={S.close}><Icon name="close" size={19} /></button>
          </div>
        </div>

        <div class="support-hero">
          <div class="heart-orb"><Icon name="heart" size={29} /></div>
          <div>
            <h3>{S.supportLeadTitle}</h3>
            <p>{S.supportLead}</p>
          </div>
        </div>

        <div class="wallet-list">
          <div class="wallet-card btc">
            <div class="wallet-head">
              <span class="wallet-badge">BTC</span>
              <span class="wallet-network">Bitcoin · BTC</span>
              <span class="wallet-icon"><Icon name="heart" size={13} /></span>
            </div>
            <div class="wallet-row">
              <code>{BTC}</code>
              <button class="wallet-copy" class:copied={copied === 'btc'} type="button" onclick={() => copyWallet(BTC, 'btc')} aria-label={S.btcAria}>
                {#if copied === 'btc'}<Icon name="check" size={14} /> {S.copied}{:else}<Icon name="copy" size={14} /> {S.copy}{/if}
              </button>
            </div>
          </div>

          <div class="wallet-card usdt">
            <div class="wallet-head">
              <span class="wallet-badge">USDT</span>
              <span class="wallet-network">Tether USD · TRC-20</span>
              <span class="wallet-icon"><Icon name="heart" size={13} /></span>
            </div>
            <div class="wallet-row">
              <code>{USDT}</code>
              <button class="wallet-copy" class:copied={copied === 'usdt'} type="button" onclick={() => copyWallet(USDT, 'usdt')} aria-label={S.usdtAria}>
                {#if copied === 'usdt'}<Icon name="check" size={14} /> {S.copied}{:else}<Icon name="copy" size={14} /> {S.copy}{/if}
              </button>
            </div>
          </div>
        </div>

        <p class="support-note"><Icon name="info" size={15} /><span>{S.networkNote}</span></p>
        <div class="support-thanks"><Icon name="heart" size={14} /><span>{S.thanks}</span></div>
        <button class="btn btn-ghost btn-block about-back" type="button" onclick={() => go('about')}><Icon name="arrow-left" size={16} /> {S.back}</button>
      {/if}
    </div>
  </div>
{/if}

<style>
  .about-overlay { z-index: 140; }
  .about-card {
    width: min(570px, 100%);
    max-height: 100%;
    padding: 25px 26px 19px;
    overflow-y: auto;
    border: 1px solid rgba(244, 223, 189, 0.18);
    border-radius: 22px;
    background:
      radial-gradient(ellipse at 18% 0%, rgba(231, 165, 77, 0.13), transparent 44%),
      linear-gradient(155deg, #1b231c 0%, #101511 58%, #0b100d 100%);
    box-shadow: 0 30px 90px rgba(0, 0, 0, 0.7), inset 0 1px 0 rgba(255, 255, 255, 0.07);
  }
  .about-head { margin-bottom: 15px; }
  .about-head-actions { display: flex; align-items: center; gap: 5px; }
  .about-head-actions .modal-close { position: static; flex: 0 0 auto; }
  .about-brand-row { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 10px; padding: 12px 14px; border: 1px solid rgba(244, 223, 189, 0.1); border-radius: 13px; background: rgba(5, 9, 7, 0.31); }
  .about-brand :global(.brand-copy strong) { font-size: 23px; }
  .about-brand :global(.brand-copy small) { font-size: 8.5px; letter-spacing: 0.15em; }
  .about-brand :global(.brand) { gap: 9px; }
  .version-pill { padding: 4px 10px; border: 1px solid rgba(231, 165, 77, 0.24); border-radius: 99px; color: #d8b57f; font-family: var(--font-label); font-size: 9px; font-weight: 600; letter-spacing: 0.1em; text-transform: uppercase; white-space: nowrap; }
  .about-lead { margin-top: 14px; color: #d6c9b5; font-size: 13.5px; line-height: 1.64; }
  .about-facts { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 11px; }
  .about-facts span { display: inline-flex; align-items: center; gap: 6px; padding: 4px 9px; border: 1px solid rgba(244, 223, 189, 0.1); border-radius: 99px; background: rgba(5, 9, 7, 0.27); color: #b6ab97; font-family: var(--font-label); font-size: 9.5px; font-weight: 500; letter-spacing: 0.045em; white-space: nowrap; }
  .about-facts i { width: 4px; height: 4px; border-radius: 50%; background: var(--amber); box-shadow: 0 0 6px rgba(231, 165, 77, 0.6); }

  .dev-card { position: relative; display: flex; align-items: flex-start; gap: 13px; margin-top: 15px; padding: 14px 13px; border: 1px solid rgba(244, 223, 189, 0.12); border-radius: 14px; background: linear-gradient(125deg, rgba(231, 165, 77, 0.085), transparent 48%), rgba(6, 10, 8, 0.42); }
  .dev-avatar { position: relative; flex: 0 0 auto; width: 52px; height: 58px; display: grid; place-items: center; border: 1px solid rgba(255, 215, 157, 0.44); border-radius: 12px; background: radial-gradient(circle at 32% 24%, #967449, #3e3020 70%); box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.18), 0 7px 16px rgba(0, 0, 0, 0.35); }
  .dev-avatar span { color: #ffe4b6; font-family: var(--font-display); font-size: 22px; letter-spacing: 0.04em; line-height: 1; }
  .dev-avatar i { position: absolute; right: -4px; bottom: -4px; width: 15px; height: 15px; border: 2px solid #121a14; border-radius: 50%; background: #f0b15d; box-shadow: 0 0 8px rgba(240, 177, 93, 0.45); }
  .dev-copy { min-width: 0; flex: 1; }
  .dev-label { display: block; color: #9f9584; font-family: var(--font-label); font-size: 9px; font-weight: 500; letter-spacing: 0.15em; text-transform: uppercase; line-height: 1.2; }
  .dev-copy strong { display: block; margin-top: 2px; color: #f9e8cf; font-family: var(--font-display); font-size: 26px; font-weight: 400; line-height: 1.05; letter-spacing: 0.025em; }
  .dev-copy p { margin-top: 5px; color: #a9a08f; font-size: 11px; line-height: 1.48; }
  .dev-note { position: absolute; right: 11px; top: 11px; display: inline-flex; align-items: center; gap: 4px; color: #bd9c6c; font-family: Georgia, 'Times New Roman', serif; font-size: 10px; font-style: italic; white-space: nowrap; }
  .dev-note :global(svg) { opacity: 0.75; }

  .about-actions { display: grid; grid-template-columns: 1.1fr 1fr; gap: 8px; margin-top: 15px; }
  .about-actions .btn { min-height: 46px; font-size: 11.5px; letter-spacing: 0.045em; padding: 0 11px; border-radius: 99px; }
  .about-privacy { display: flex; align-items: flex-start; gap: 7px; margin-top: 13px; color: #918a7c; font-size: 10.5px; line-height: 1.45; }
  .about-privacy :global(svg) { flex: 0 0 auto; margin-top: 1px; color: #9aaf9b; opacity: 0.85; }
  .about-foot { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 3px 12px; margin-top: 14px; padding-top: 11px; border-top: 1px solid rgba(244, 223, 189, 0.09); color: #776f61; font-family: var(--font-label); font-size: 8.5px; font-weight: 500; letter-spacing: 0.05em; }
  .about-foot span:last-child { color: #958a77; }

  .support-hero { display: flex; align-items: flex-start; gap: 12px; margin-top: -3px; }
  .heart-orb { flex: 0 0 auto; width: 56px; height: 56px; display: grid; place-items: center; border: 1px solid rgba(255, 205, 143, 0.42); border-radius: 50%; background: radial-gradient(circle at 34% 26%, #9d6b3d, #452a1d 72%); color: #ffe0b0; box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16), 0 8px 20px rgba(0, 0, 0, 0.35), 0 0 26px rgba(231, 165, 77, 0.12); }
  .support-hero h3 { color: #f6e7ce; font-family: var(--font-display); font-size: 23px; font-weight: 400; line-height: 1.12; }
  .support-hero p { margin-top: 5px; color: #b0a694; font-size: 12px; line-height: 1.5; }
  .wallet-list { display: flex; flex-direction: column; gap: 8px; margin-top: 15px; }
  .wallet-card { padding: 10px 11px 10px 12px; border: 1px solid rgba(244, 223, 189, 0.11); border-radius: 12px; background: rgba(5, 9, 7, 0.37); }
  .wallet-head { display: flex; align-items: center; gap: 7px; margin-bottom: 6px; }
  .wallet-badge { display: inline-flex; align-items: center; height: 20px; padding: 0 7px; border-radius: 6px; font-family: var(--font-label); font-size: 9px; font-weight: 700; letter-spacing: 0.075em; line-height: 1; }
  .wallet-card.btc .wallet-badge { color: #2b1a08; background: linear-gradient(180deg, #fbca82, #e4a24b); }
  .wallet-card.usdt .wallet-badge { color: #0d261b; background: linear-gradient(180deg, #a4d6b6, #69ae8b); }
  .wallet-network { color: #b1a693; font-family: var(--font-label); font-size: 10px; font-weight: 500; letter-spacing: 0.05em; }
  .wallet-icon { margin-left: auto; color: #927c60; opacity: 0.65; }
  .wallet-row { display: flex; align-items: stretch; gap: 6px; }
  .wallet-row code { flex: 1; min-width: 0; display: flex; align-items: center; padding: 8px 9px; border: 1px solid rgba(244, 223, 189, 0.1); border-radius: 8px; background: rgba(2, 5, 4, 0.52); color: #e5d4b7; font-family: ui-monospace, 'Cascadia Mono', Consolas, monospace; font-size: 11px; line-height: 1.4; letter-spacing: 0.008em; overflow-wrap: anywhere; user-select: text; }
  .wallet-copy { flex: 0 0 auto; display: inline-flex; align-items: center; justify-content: center; gap: 5px; min-width: 112px; padding: 0 10px; border: 1px solid rgba(244, 223, 189, 0.15); border-radius: 8px; background: rgba(20, 27, 21, 0.8); color: #e1c792; font-family: var(--font-label); font-size: 10px; font-weight: 600; letter-spacing: 0.03em; line-height: 1.1; white-space: nowrap; transition: border-color 0.16s ease, background 0.16s ease, color 0.16s ease; }
  .wallet-copy:hover { border-color: rgba(255, 204, 130, 0.5); background: rgba(71, 51, 26, 0.65); color: #ffe0ad; }
  .wallet-copy.copied { border-color: rgba(143, 190, 151, 0.5); background: rgba(35, 64, 43, 0.6); color: #c8e4c9; }
  .support-note { display: flex; align-items: flex-start; gap: 7px; margin-top: 12px; color: #9a9182; font-size: 10.5px; line-height: 1.45; }
  .support-note :global(svg) { flex: 0 0 auto; margin-top: 1px; color: #bda273; opacity: 0.9; }
  .support-thanks { display: flex; align-items: center; justify-content: center; gap: 5px; margin-top: 14px; color: #d8b98a; font-family: Georgia, 'Times New Roman', serif; font-size: 12.5px; font-style: italic; }
  .support-thanks :global(svg) { color: #d28b75; opacity: 0.85; }
  .about-back { margin-top: 9px; min-height: 37px; color: #a09787; font-size: 11px; }

  @media (max-width: 640px) {
    .about-overlay { padding: 8px; align-items: center; }
    .about-card { padding: 19px 14px calc(14px + var(--safe-bottom)); border-radius: 19px; max-height: 100%; }
    .about-head { margin-bottom: 11px; }
    .about-brand-row { padding: 9px 10px; gap: 7px; }
    .about-brand :global(.brand-copy strong) { font-size: 20px; }
    .about-brand :global(.brand-copy small) { display: none; }
    .version-pill { font-size: 8px; padding: 3px 8px; letter-spacing: 0.065em; }
    .about-lead { margin-top: 11px; font-size: 12.5px; line-height: 1.56; }
    .about-facts { gap: 4px; margin-top: 8px; }
    .about-facts span { font-size: 8.5px; padding: 3px 7px; gap: 4px; }
    .dev-card { gap: 10px; padding: 11px 10px; margin-top: 11px; }
    .dev-avatar { width: 46px; height: 52px; }
    .dev-avatar span { font-size: 19px; }
    .dev-copy strong { font-size: 23px; }
    .dev-copy p { font-size: 10.5px; }
    .dev-note { display: none; }
    .about-actions { grid-template-columns: 1fr; gap: 6px; margin-top: 11px; }
    .about-actions .btn { min-height: 43px; }
    .about-privacy { margin-top: 10px; font-size: 10px; }
    .about-foot { margin-top: 11px; padding-top: 9px; font-size: 8px; }
    .about-head-actions .modal-close { width: 36px; height: 36px; min-height: 0; }
    .support-hero { gap: 10px; }
    .heart-orb { width: 48px; height: 48px; }
    .heart-orb :global(svg) { width: 25px; height: 25px; }
    .support-hero h3 { font-size: 21px; }
    .support-hero p { font-size: 11.5px; line-height: 1.46; }
    .wallet-list { margin-top: 11px; gap: 6px; }
    .wallet-card { padding: 8px 8px 8px 9px; }
    .wallet-row { flex-wrap: wrap; gap: 5px; }
    .wallet-row code { flex-basis: 100%; padding: 7px 8px; font-size: 10.5px; }
    .wallet-copy { flex: 1 1 auto; min-height: 35px; }
    .support-note { margin-top: 9px; font-size: 10px; }
    .support-thanks { margin-top: 10px; font-size: 12px; }
    .about-back { margin-top: 6px; min-height: 34px; }
  }
</style>
