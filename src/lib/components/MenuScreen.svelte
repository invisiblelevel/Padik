<script lang="ts">
  import BrandMark from './BrandMark.svelte';
  import Icon from './Icon.svelte';
  import SceneBackdrop from './SceneBackdrop.svelte';
  import { app } from '../state.svelte';
  import { initials } from '../format';
  import { playSound } from '../sound';
  import { profile } from '../profile.svelte';

  const ru = {
    kicker: 'Подъезд', since: 'с 1998 года', title: 'ПАДИК',
    tagline: ['Карты.', 'Свои.', 'До утра.'],
    lead: 'Дурак и техасский холдем на старом столе, где дым не выветривается, а фарт решает не всё. Собирай своих — играй с ботами или по локальной сети.',
    play: 'Сесть за стол', playSub: 'с ботами · офлайн', net: 'По сети', netSub: 'Wi-Fi или точка доступа',
    meta: ['Дурак', 'Техасский холдем', '3 уровня ботов', 'Фарт 7%'],
    noteLabel: 'памятка', noteTitle: 'Правила падика', note: ['Не крысят.', 'Не палят карты.', 'Фарт — дело случая.'], noteSign: '— двор помнит',
    foot: 'Без аккаунтов. Без интернета. Всё по-своему.', footLuck: 'Как работает фарт?', about: 'Об игре', profile: 'Статистика', version: 'v1.0.1A · Падик',
    nickLabel: 'позывной', settings: 'Настройки', rules: 'Правила', musicOn: 'Выключить музыку', musicOff: 'Включить музыку',
    nameTitle: 'Как тебя звать?', nameKicker: 'Твой позывной', nameHelp: 'Так тебя увидят за столом. Можно дворовое погоняло — никто не осудит.',
    nameField: 'Позывной', namePlaceholder: 'Например, Бродяга', cancel: 'Отмена', save: 'Запомнить', changeName: 'Изменить позывной', close: 'Закрыть',
    saved: 'Позывной записан. Теперь ты в теме.', nowPlaying: 'Night Window',
  };
  const en = {
    kicker: 'The stairwell', since: 'since 1998', title: 'PADIK',
    tagline: ['Cards.', 'Your crowd.', 'Till morning.'],
    lead: 'Durak and Texas Hold’em on an old table where the smoke never clears and luck never tells the whole story. Gather your people — play bots offline or connect over a local network.',
    play: 'Take a seat', playSub: 'vs bots · offline', net: 'Play by network', netSub: 'Wi‑Fi or hotspot',
    meta: ['Durak', 'Texas Hold’em', '3 bot levels', 'Luck 7%'],
    noteLabel: 'house rules', noteTitle: 'Padik rules', note: ['No cheating.', 'No flashing cards.', 'Luck is a coin toss.'], noteSign: '— the yard remembers',
    foot: 'No accounts. No internet. Just your own rules.', footLuck: 'How does luck work?', about: 'About', profile: 'Statistics', version: 'v1.0.1A · Padik',
    nickLabel: 'nickname', settings: 'Settings', rules: 'Rules', musicOn: 'Turn music off', musicOff: 'Turn music on',
    nameTitle: 'What’s your name?', nameKicker: 'Your nickname', nameHelp: 'This is how the table will see you. A yard alias is perfectly fine.',
    nameField: 'Nickname', namePlaceholder: 'e.g. Brod', cancel: 'Cancel', save: 'Save it', changeName: 'Change nickname', close: 'Close',
    saved: 'Nickname saved. You’re in.', nowPlaying: 'Night Window',
  };
  const S = $derived(app.language === 'ru' ? ru : en);
  const coinsLabel = $derived(new Intl.NumberFormat(app.language === 'ru' ? 'ru-RU' : 'en-US').format(profile.coins));

  let nameOpen = $state(false);
  let draftName = $state('');
  let nameInput: HTMLInputElement | undefined = $state();

  function openName() {
    if (app.language === 'ru' && app.playerName === 'Brod') draftName = 'Бродяга';
    else if (app.language === 'en' && app.playerName === 'Бродяга') draftName = 'Brod';
    else draftName = app.playerName;
    nameOpen = true;
    playSound('click');
    queueMicrotask(() => nameInput?.focus());
  }

  function saveName(event?: SubmitEvent) {
    event?.preventDefault();
    app.saveName(draftName);
    nameOpen = false;
    app.showToast(S.saved, 'success');
    playSound('click');
  }
</script>

<svelte:window onkeydown={(event) => { if (event.key === 'Escape' && nameOpen) nameOpen = false; }} />

<section class="menu-screen">
  <SceneBackdrop active={true} />

  <header class="menu-top up" style="--d:.04s">
    <BrandMark />
    <div class="top-actions">
      <button class="name-chip" type="button" onclick={openName} aria-label={S.changeName}>
        <span class="name-avatar">{initials(app.playerName)}</span>
        <span class="name-copy">
          <small>{S.nickLabel}</small>
          <strong>{app.playerName}</strong>
        </span>
      </button>
      <button
        class="btn btn-icon btn-ghost top-icon music-btn"
        class:active={app.musicEnabled}
        type="button"
        onclick={() => app.toggleMusic()}
        aria-label={app.musicEnabled ? S.musicOn : S.musicOff}
        title={app.musicEnabled ? `${S.nowPlaying} · ${S.musicOn}` : S.musicOff}
      >
        <Icon name="music" size={19} />
      </button>
      <button
        class="btn btn-icon btn-ghost top-icon"
        type="button"
        onclick={() => app.openSettings()}
        aria-label={S.settings}
        title={S.settings}
      >
        <Icon name="settings" size={19} />
      </button>
      <button
        class="btn btn-icon btn-ghost top-icon"
        type="button"
        onclick={() => app.openAbout()}
        aria-label={S.about}
        title={S.about}
      >
        <Icon name="info" size={19} />
      </button>
    </div>
  </header>

  <div class="menu-content">
    <div class="hero">
      <div class="hero-kicker up" style="--d:.12s">
        <span>{S.kicker}</span><i></i><span>{S.since}</span>
      </div>
      <h1 class="hero-title up" style="--d:.18s">{S.title}</h1>
      <div class="hero-tagline up" style="--d:.25s">
        {#each S.tagline as line}<span>{line}</span>{/each}
      </div>
      <p class="hero-lead up" style="--d:.32s">{S.lead}</p>

      <div class="hero-actions up" style="--d:.4s">
        <button class="btn btn-primary btn-xl hero-btn" type="button" onclick={() => app.openPicker('bots')}>
          <Icon name="cards" size={23} />
          <span class="hero-btn-copy"><strong>{S.play}</strong><small>{S.playSub}</small></span>
          <span class="hero-btn-arrow"><Icon name="arrow-right" size={21} /></span>
        </button>
        <button class="btn btn-secondary btn-xl hero-btn" type="button" onclick={() => app.openPicker('host')}>
          <Icon name="wifi" size={23} />
          <span class="hero-btn-copy"><strong>{S.net}</strong><small>{S.netSub}</small></span>
        </button>
      </div>

      <div class="hero-meta up" style="--d:.48s">
        {#each S.meta as item}<span><i></i>{item}</span>{/each}
      </div>
    </div>

    <aside class="paper-note up" style="--d:.52s" aria-label={S.noteTitle}>
      <span class="tape" aria-hidden="true"></span>
      <span class="note-pin">{S.noteLabel}</span>
      <h2>{S.noteTitle}</h2>
      <ol>
        {#each S.note as line, index}
          <li><b>{String(index + 1).padStart(2, '0')}</b><span>{line}</span></li>
        {/each}
      </ol>
      <div class="note-sign">{S.noteSign}</div>
    </aside>
  </div>

  <footer class="menu-foot up" style="--d:.58s">
    <span class="foot-line"><i></i> {S.foot}</span>
    <button type="button" class="foot-link" onclick={() => app.openAbout()}>{S.about}</button>
    <button type="button" class="foot-link foot-profile" onclick={() => app.openProfile()}>{S.profile} · {coinsLabel} ₽</button>
    <button type="button" class="foot-link" onclick={() => app.openRules('luck')}>{S.footLuck}</button>
    <button type="button" class="now-playing" class:playing={app.musicEnabled} onclick={() => app.toggleMusic()} aria-label={app.musicEnabled ? S.musicOn : S.musicOff}>
      <span class="eq" aria-hidden="true"><i></i><i></i><i></i></span>
      <span>{S.nowPlaying}</span>
    </button>
    <span class="foot-version">{S.version}</span>
  </footer>

  {#if nameOpen}
    <div class="overlay" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) nameOpen = false; }}>
      <div class="modal-card name-modal" role="dialog" aria-modal="true" aria-labelledby="name-title">
        <form onsubmit={saveName}>
          <div class="modal-head">
            <div>
              <div class="eyebrow">{S.nameKicker}</div>
              <h2 class="modal-title" id="name-title">{S.nameTitle}</h2>
            </div>
            <button class="modal-close" type="button" onclick={() => (nameOpen = false)} aria-label={S.close}>
              <Icon name="close" size={19} />
            </button>
          </div>
          <p class="name-help">{S.nameHelp}</p>
          <label class="field-label" for="nickname-input">{S.nameField}</label>
          <input id="nickname-input" class="text-input" bind:this={nameInput} bind:value={draftName} maxlength="20" autocomplete="off" placeholder={S.namePlaceholder} />
          <div class="name-modal-actions">
            <button class="btn btn-ghost" type="button" onclick={() => (nameOpen = false)}>{S.cancel}</button>
            <button class="btn btn-primary" type="submit"><Icon name="check" size={18} /> {S.save}</button>
          </div>
        </form>
      </div>
    </div>
  {/if}
</section>

<style>
  .menu-screen { position: relative; height: 100dvh; min-height: 520px; overflow: hidden; isolation: isolate; }
  .up { animation: fade-up 0.72s cubic-bezier(0.2, 0.75, 0.2, 1) both; animation-delay: var(--d, 0s); }
  .menu-top { position: absolute; z-index: 5; top: 0; left: 0; right: 0; display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: calc(24px + var(--safe-top)) calc(40px + var(--safe-right)) 0 calc(40px + var(--safe-left)); }
  .top-actions { display: flex; align-items: center; gap: 7px; }
  .name-chip { display: inline-flex; align-items: center; gap: 9px; height: 44px; padding: 4px 12px 4px 5px; border: 1px solid var(--line); border-radius: 99px; background: rgba(9, 13, 11, 0.52); color: var(--cream); backdrop-filter: blur(14px); -webkit-backdrop-filter: blur(14px); transition: border-color 0.18s ease, background 0.18s ease, transform 0.18s ease; }
  .name-chip:hover { border-color: rgba(255, 210, 144, 0.42); background: rgba(17, 23, 19, 0.76); transform: translateY(-1px); }
  .name-avatar { width: 34px; height: 34px; display: grid; place-items: center; border-radius: 50%; background: radial-gradient(circle at 35% 25%, #6b8a71, #2c4a3a 68%); border: 1px solid rgba(255, 211, 150, 0.45); color: var(--amber-light); font-family: var(--font-label); font-size: 12px; font-weight: 700; letter-spacing: 0.04em; box-shadow: inset 0 1px 2px rgba(255, 255, 255, 0.16); }
  .name-copy { display: flex; flex-direction: column; align-items: flex-start; gap: 1px; line-height: 1.15; max-width: 130px; }
  .name-copy small { font-family: var(--font-label); font-size: 8.5px; font-weight: 500; letter-spacing: 0.16em; text-transform: uppercase; color: var(--muted); }
  .name-copy strong { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 12.5px; font-weight: 600; }
  .top-icon { width: 42px; height: 42px; background: rgba(9, 13, 11, 0.4); border-color: transparent; color: var(--cream-soft); }
  .top-icon:hover { background: rgba(17, 23, 19, 0.78) !important; }
  .music-btn.active { color: var(--amber-light); background: rgba(66, 48, 24, 0.6); border-color: rgba(231, 165, 77, 0.28); }

  .menu-content { position: relative; z-index: 3; height: 100%; display: flex; align-items: flex-end; justify-content: space-between; gap: 24px; padding: 112px calc(44px + var(--safe-right)) calc(78px + var(--safe-bottom)) calc(54px + var(--safe-left)); }
  .hero { width: min(690px, 58vw); display: flex; flex-direction: column; align-items: flex-start; }
  .hero-kicker { display: flex; align-items: center; gap: 12px; margin-bottom: 14px; margin-left: 6px; color: var(--amber-light); font-family: var(--font-label); font-size: 13px; font-weight: 600; letter-spacing: 0.26em; text-transform: uppercase; text-shadow: 0 1px 10px rgba(0, 0, 0, 0.75); }
  .hero-kicker i { display: inline-block; width: 32px; height: 1px; background: var(--amber-light); opacity: 0.75; }
  .hero-title { position: relative; margin-left: -5px; font-family: var(--font-display); font-size: clamp(78px, 11.2vw, 166px); font-weight: 400; line-height: 0.86; letter-spacing: 0.012em; color: #f4e7d0; background: linear-gradient(180deg, #fff8e9 0%, #f0e0c5 48%, #c7ab82 100%); -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent; filter: drop-shadow(0 4px 0 rgba(5, 7, 6, 0.56)) drop-shadow(0 26px 38px rgba(0, 0, 0, 0.54)); }
  .hero-tagline { display: flex; flex-wrap: wrap; gap: 0.5em; margin-top: 17px; color: var(--amber-light); font-family: var(--font-label); font-size: clamp(17px, 1.7vw, 23px); font-weight: 600; letter-spacing: 0.13em; line-height: 1.15; text-transform: uppercase; text-shadow: 0 2px 16px rgba(0, 0, 0, 0.72); }
  .hero-tagline span:nth-child(2) { color: #f1e6d2; }
  .hero-lead { max-width: 535px; margin-top: 16px; color: rgba(240, 229, 209, 0.86); font-size: 15px; font-weight: 450; line-height: 1.67; text-shadow: 0 1px 14px rgba(0, 0, 0, 0.7); }
  .hero-actions { display: flex; flex-wrap: wrap; gap: 12px; margin-top: 26px; }
  .hero-btn { justify-content: flex-start; gap: 13px; height: 68px; min-height: 68px; padding: 0 21px; text-transform: none; letter-spacing: 0.03em; min-width: 0; flex: 0 1 auto; }
  .hero-btn > :global(svg):first-child { flex: 0 0 auto; opacity: 0.9; }
  .hero-btn-copy { display: flex; flex-direction: column; align-items: flex-start; gap: 3px; text-align: left; line-height: 1.12; }
  .hero-btn-copy strong { font-family: var(--font-label); font-size: 18px; font-weight: 700; letter-spacing: 0.065em; text-transform: uppercase; }
  .hero-btn-copy small { font-family: var(--font-body); font-size: 10.5px; font-weight: 600; letter-spacing: 0.015em; opacity: 0.72; white-space: nowrap; }
  .btn-primary.hero-btn .hero-btn-copy small { opacity: 0.66; }
  .hero-btn-arrow { display: grid; place-items: center; margin-left: auto; padding-left: 9px; opacity: 0.85; transition: transform 0.2s ease; }
  .hero-btn:hover .hero-btn-arrow { transform: translateX(4px); }
  .hero-meta { display: flex; flex-wrap: wrap; gap: 8px 20px; margin-top: 22px; color: rgba(235, 223, 202, 0.76); font-family: var(--font-label); font-size: 11px; font-weight: 500; letter-spacing: 0.13em; text-transform: uppercase; text-shadow: 0 1px 10px rgba(0, 0, 0, 0.8); }
  .hero-meta span { display: inline-flex; align-items: center; gap: 8px; white-space: nowrap; }
  .hero-meta i { width: 4px; height: 4px; border-radius: 50%; background: var(--amber); box-shadow: 0 0 7px rgba(231, 165, 77, 0.7); }

  .paper-note { position: relative; align-self: flex-end; flex: 0 0 auto; width: 248px; margin: 0 3.2vw 30px 0; padding: 27px 23px 19px 25px; color: #33291d; background: repeating-linear-gradient(0deg, transparent 0 27px, rgba(77, 57, 33, 0.11) 27px 28px), radial-gradient(ellipse at 18% 12%, #f3e4c4 0%, #e2cfa9 55%, #cdb58c 100%); border-radius: 3px 4px 5px 3px; box-shadow: 0 2px 0 rgba(255, 255, 255, 0.28) inset, 0 18px 36px rgba(0, 0, 0, 0.48), 0 3px 7px rgba(0, 0, 0, 0.4); transform: rotate(2.4deg); font-family: Georgia, 'Times New Roman', serif; opacity: 0.96; }
  .tape { position: absolute; top: -13px; left: 50%; width: 76px; height: 27px; transform: translateX(-50%) rotate(-4deg); background: linear-gradient(100deg, rgba(226, 210, 167, 0.78), rgba(196, 177, 126, 0.72)); box-shadow: 0 2px 4px rgba(0, 0, 0, 0.25); opacity: 0.9; clip-path: polygon(3% 4%, 99% 0%, 96% 95%, 0% 100%, 2% 50%); }
  .note-pin { display: block; font-family: var(--font-label); font-size: 9px; font-weight: 600; letter-spacing: 0.2em; color: #7c5a32; text-transform: uppercase; }
  .paper-note h2 { margin-top: 5px; font-family: Georgia, 'Times New Roman', serif; font-size: 24px; font-weight: 700; line-height: 1.08; color: #2c2318; }
  .paper-note ol { list-style: none; display: flex; flex-direction: column; gap: 9px; margin: 18px 0 0; padding: 0; }
  .paper-note li { display: flex; align-items: baseline; gap: 10px; font-size: 14.5px; line-height: 1.3; color: #3e3324; }
  .paper-note li b { font-family: var(--font-label); font-size: 10px; letter-spacing: 0.06em; color: #9c6a2e; }
  .note-sign { margin-top: 19px; text-align: right; font-size: 12.5px; font-style: italic; color: #735b3d; }

  .menu-foot { position: absolute; z-index: 4; left: calc(44px + var(--safe-left)); right: calc(44px + var(--safe-right)); bottom: calc(21px + var(--safe-bottom)); display: flex; align-items: center; gap: 22px; color: rgba(233, 221, 201, 0.52); font-family: var(--font-label); font-size: 10px; font-weight: 500; letter-spacing: 0.12em; text-transform: uppercase; pointer-events: none; }
  .foot-line { display: inline-flex; align-items: center; gap: 9px; }
  .foot-line i { width: 5px; height: 5px; border-radius: 50%; background: #8fbe97; box-shadow: 0 0 8px rgba(143, 190, 151, 0.6); }
  .foot-link { pointer-events: auto; border: 0; padding: 0; background: none; color: rgba(255, 208, 139, 0.82); font: inherit; letter-spacing: inherit; text-transform: inherit; text-underline-offset: 4px; text-decoration: underline; text-decoration-color: rgba(255, 208, 139, 0.35); }
  .foot-link:hover { color: var(--amber-light); }
  .now-playing { pointer-events: auto; display: inline-flex; align-items: center; gap: 7px; height: 24px; padding: 0 8px; border: 1px solid rgba(244, 223, 189, 0.1); border-radius: 99px; background: rgba(7, 11, 9, 0.35); color: #aba290; font: inherit; letter-spacing: 0.1em; text-transform: uppercase; transition: color 0.16s ease, border-color 0.16s ease; }
  .now-playing:hover { color: var(--amber-light); border-color: rgba(231, 165, 77, 0.3); }
  .now-playing.playing { color: #dfbd8c; }
  .eq { display: inline-flex; align-items: flex-end; gap: 2px; height: 11px; }
  .eq i { width: 2px; height: 4px; background: currentColor; border-radius: 1px; opacity: 0.5; }
  .now-playing.playing .eq i { animation: eq-bounce 0.9s ease-in-out infinite; opacity: 0.95; }
  .now-playing.playing .eq i:nth-child(2) { animation-delay: 0.18s; }
  .now-playing.playing .eq i:nth-child(3) { animation-delay: 0.34s; }
  .foot-version { margin-left: auto; }

  .name-modal { width: min(470px, 100%); }
  .name-help { margin: -6px 0 20px; color: var(--muted); font-size: 13.5px; line-height: 1.55; }
  .name-modal-actions { display: flex; justify-content: flex-end; gap: 9px; margin-top: 24px; }
  @keyframes eq-bounce { 0%, 100% { height: 3px; } 50% { height: 11px; } }

  @media (max-width: 1180px) {
    .paper-note { display: none; }
    .hero { width: min(720px, 82vw); }
    .menu-content { padding-left: 5vw; padding-right: 5vw; }
  }
  @media (max-height: 710px) and (min-width: 721px) {
    .menu-content { padding-top: 90px; padding-bottom: 64px; }
    .hero-title { font-size: clamp(68px, 13.5vh, 116px); }
    .hero-lead { margin-top: 11px; font-size: 13.5px; line-height: 1.55; }
    .hero-tagline { margin-top: 11px; }
    .hero-actions { margin-top: 17px; }
    .hero-btn { height: 58px; min-height: 58px; padding: 0 17px; }
    .hero-btn-copy strong { font-size: 16px; }
    .hero-btn-copy small { font-size: 9.5px; }
    .hero-meta { margin-top: 14px; }
    .hero-kicker { margin-bottom: 8px; }
  }
  @media (max-width: 720px) {
    .menu-screen { min-height: 540px; overflow-y: auto; }
    .menu-top { padding: calc(14px + var(--safe-top)) calc(14px + var(--safe-right)) 0 calc(14px + var(--safe-left)); gap: 8px; }
    .menu-top :global(.brand-copy small) { display: none; }
    .menu-top :global(.brand-copy strong) { font-size: 20px; }
    .menu-top :global(.brand-mark) { width: 34px; height: 38px; }
    .menu-top :global(.mark-card) { width: 23px; height: 32px; left: 6px; }
    .menu-top :global(.mark-card.front) { font-size: 18px; }
    .top-actions { gap: 3px; }
    .name-chip { height: 40px; gap: 4px; padding: 3px 8px 3px 4px; }
    .name-avatar { width: 30px; height: 30px; font-size: 10px; }
    .name-copy { max-width: 72px; }
    .name-copy small { display: none; }
    .name-copy strong { font-size: 11px; }
    .top-icon { width: 39px !important; height: 39px; min-height: 0; }
    .menu-content { align-items: flex-end; min-height: 100%; padding: 250px calc(20px + var(--safe-right)) calc(78px + var(--safe-bottom)) calc(22px + var(--safe-left)); }
    .hero { width: 100%; }
    .hero-kicker { font-size: 10.5px; letter-spacing: 0.2em; margin-bottom: 11px; margin-left: 2px; }
    .hero-kicker i { width: 23px; }
    .hero-title { font-size: clamp(76px, 25vw, 112px); margin-left: -2px; }
    .hero-tagline { margin-top: 13px; font-size: 16px; gap: 0.42em; letter-spacing: 0.1em; }
    .hero-lead { margin-top: 12px; font-size: 13.5px; line-height: 1.58; max-width: 380px; }
    .hero-actions { flex-direction: column; gap: 10px; margin-top: 21px; width: 100%; }
    .hero-btn { width: 100%; height: 62px; min-height: 62px; flex: 0 0 auto; }
    .hero-btn-copy strong { font-size: 17px; }
    .hero-meta { gap: 7px 15px; margin-top: 17px; font-size: 9.5px; letter-spacing: 0.1em; }
    .menu-foot { position: absolute; left: calc(21px + var(--safe-left)); right: calc(21px + var(--safe-right)); bottom: calc(15px + var(--safe-bottom)); gap: 10px; font-size: 8.5px; letter-spacing: 0.08em; flex-wrap: wrap; }
    .foot-line { display: none; }
    .foot-version { margin-left: auto; }
    .now-playing { height: 22px; padding: 0 6px; font-size: 8px; }
    .name-modal-actions { flex-direction: column-reverse; }
    .name-modal-actions .btn { width: 100%; }
  }
  @media (max-width: 430px) {
    .name-copy { display: none; }
    .name-chip { padding: 3px; }
  }
  @media (max-width: 380px) {
    .menu-content { padding-top: 226px; }
    .hero-lead { font-size: 13px; }
    .hero-title { font-size: 80px; }
    .hero-tagline { font-size: 14.5px; }
    .hero-meta span:nth-child(3) { display: none; }
  }
  @media (max-height: 700px) and (max-width: 720px) {
    .menu-content { align-items: flex-start; padding-top: 136px; padding-bottom: 92px; min-height: 100%; }
    .hero-title { font-size: 76px; }
    .hero-lead { display: none; }
    .hero-actions { margin-top: 16px; }
    .hero-btn { height: 56px; min-height: 56px; }
  }
</style>
