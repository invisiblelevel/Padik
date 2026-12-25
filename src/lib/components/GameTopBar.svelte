<script lang="ts">
  import BrandMark from './BrandMark.svelte';
  import Icon from './Icon.svelte';
  import { app } from '../state.svelte';
  import { playSound } from '../sound';

  const ru = {
    settings: 'Настройки', leave: 'Выйти из-за стола',
    leaveKicker: 'Покинуть стол', titleHost: 'Закрыть стол?', titleOffline: 'Выйти из партии?', titleGuest: 'Выйти из-за стола?',
    copyHost: 'Гости отключатся, а стол закроется. Партия не сохранится.',
    copyGuest: 'Ты вернёшься в меню. Хозяин сможет продолжить партию без тебя.',
    copyOffline: 'Текущая партия не сохранится. Вернёшься в меню и сможешь начать новую.',
    stay: 'Остаться', leaveBtn: 'Выйти', close: 'Закрыть',
  };
  const en = {
    settings: 'Settings', leave: 'Leave the table',
    leaveKicker: 'Leaving the table', titleHost: 'Close the table?', titleOffline: 'Quit the game?', titleGuest: 'Leave the table?',
    copyHost: 'Guests will disconnect and the table will close. The game will not be saved.',
    copyGuest: 'You will return to the menu. The host can continue without you.',
    copyOffline: 'The current game will not be saved. You will return to the menu and can start a new one.',
    stay: 'Stay', leaveBtn: 'Leave', close: 'Close',
  };
  const S = $derived(app.language === 'ru' ? ru : en);
  let leaveOpen = $state(false);

  const leaveTitle = $derived(app.kind === 'lan_host' ? S.titleHost : app.kind === 'offline' ? S.titleOffline : S.titleGuest);
  const leaveCopy = $derived(app.kind === 'lan_host' ? S.copyHost : app.kind === 'lan_client' ? S.copyGuest : S.copyOffline);

  async function confirmLeave() {
    leaveOpen = false;
    playSound('click');
    await app.leaveSession();
  }
</script>

<svelte:window onkeydown={(event) => { if (event.key === 'Escape' && leaveOpen) leaveOpen = false; }} />

<header class="game-topbar">
  <span class="top-brand"><BrandMark compact /></span>
  <div class="top-actions">
    <button class="top-btn" type="button" onclick={() => app.openSettings()} aria-label={S.settings} title={S.settings}>
      <Icon name="settings" size={19} />
    </button>
    <button class="top-btn exit-btn" type="button" onclick={() => (leaveOpen = true)} aria-label={S.leave} title={S.leave}>
      <Icon name="logout" size={19} />
    </button>
  </div>
</header>

{#if leaveOpen}
  <div class="overlay" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) leaveOpen = false; }}>
    <div class="modal-card leave-modal" role="dialog" aria-modal="true" aria-labelledby="leave-game-title">
      <div class="modal-head">
        <div>
          <div class="eyebrow">{S.leaveKicker}</div>
          <h2 class="modal-title" id="leave-game-title">{leaveTitle}</h2>
        </div>
        <button class="modal-close" type="button" onclick={() => (leaveOpen = false)} aria-label={S.close}>
          <Icon name="close" size={19} />
        </button>
      </div>
      <p class="leave-copy">{leaveCopy}</p>
      <div class="leave-actions">
        <button class="btn btn-ghost" type="button" onclick={() => (leaveOpen = false)}>{S.stay}</button>
        <button class="btn btn-danger" type="button" onclick={confirmLeave}><Icon name="logout" size={17} /> {S.leaveBtn}</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .game-topbar {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    /* Must stay above the opponents row (45): on phones the top safe-area
       inset can push the corner buttons into the same band as the labels. */
    z-index: 70;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: calc(10px + var(--safe-top)) calc(14px + var(--safe-right)) 0 calc(16px + var(--safe-left));
    pointer-events: none;
  }
  .top-brand { opacity: 0.88; pointer-events: auto; filter: drop-shadow(0 2px 8px rgba(0, 0, 0, 0.6)); }
  .top-brand :global(.brand-copy small) { display: none; }
  .top-brand :global(.brand-copy strong) { font-size: 16px; text-shadow: 0 2px 10px rgba(0, 0, 0, 0.8); }
  .top-actions { display: flex; align-items: center; gap: 4px; pointer-events: auto; }
  .top-btn {
    width: 38px;
    height: 38px;
    display: grid;
    place-items: center;
    border: 1px solid rgba(244, 223, 189, 0.1);
    border-radius: 50%;
    background: rgba(8, 12, 10, 0.42);
    color: #c5bba9;
    backdrop-filter: blur(8px);
    -webkit-backdrop-filter: blur(8px);
    transition: color 0.16s ease, background 0.16s ease, border-color 0.16s ease;
  }
  .top-btn:hover { color: var(--cream); background: rgba(17, 23, 19, 0.8); border-color: rgba(244, 223, 189, 0.25); }
  .exit-btn:hover { color: #ffc4ba; border-color: rgba(222, 102, 90, 0.3); background: rgba(85, 32, 27, 0.46); }
  .leave-modal { width: min(460px, 100%); }
  .leave-copy { margin-top: -4px; color: var(--muted); font-size: 13.5px; line-height: 1.6; }
  .leave-actions { display: flex; justify-content: flex-end; gap: 9px; margin-top: 24px; }
  @media (max-width: 640px) {
    .game-topbar { padding-top: calc(8px + var(--safe-top)); padding-left: calc(10px + var(--safe-left)); padding-right: calc(9px + var(--safe-right)); }
    .top-brand :global(.brand-copy) { display: none; }
    .top-btn { width: 36px; height: 36px; }
    .leave-actions { flex-direction: column-reverse; }
    .leave-actions .btn { width: 100%; }
  }
</style>
