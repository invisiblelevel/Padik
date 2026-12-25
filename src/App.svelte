<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from './lib/state.svelte';
  import MenuScreen from './lib/components/MenuScreen.svelte';
  import GamePicker from './lib/components/GamePicker.svelte';
  import LobbyScreen from './lib/components/LobbyScreen.svelte';
  import DurakTable from './lib/components/DurakTable.svelte';
  import PokerTable from './lib/components/PokerTable.svelte';
  import RulesModal from './lib/components/RulesModal.svelte';
  import SettingsModal from './lib/components/SettingsModal.svelte';
  import AboutModal from './lib/components/AboutModal.svelte';
  import ProfileModal from './lib/components/ProfileModal.svelte';
  import SolitaireScreen from './lib/components/SolitaireScreen.svelte';
  import MusicPlayer from './lib/components/MusicPlayer.svelte';
  import ToastHost from './lib/components/ToastHost.svelte';

  onMount(() => {
    void app.init();
  });
  const text = $derived(app.language === 'ru'
    ? { reconnecting: 'Связь прервалась — возвращаемся за стол…' }
    : { reconnecting: 'Connection lost — returning to the table…' });
</script>

<main class="app-root">
  {#if app.screen === 'menu'}
    <MenuScreen />
  {:else if app.screen === 'picker'}
    <GamePicker />
  {:else if app.screen === 'lobby' && app.snapshot}
    <LobbyScreen />
  {:else if app.screen === 'table' && app.snapshot}
    {#if app.snapshot.mode === 'durak'}
      <DurakTable />
    {:else}
      <PokerTable />
    {/if}
  {:else if app.screen === 'solitaire'}
    <SolitaireScreen />
  {:else}
    <MenuScreen />
  {/if}

  {#if app.kind === 'lan_client' && app.connection === 'reconnecting'}
    <div class="reconnect-banner" role="status" aria-live="assertive">
      <span class="spinner"></span>
      <span>{text.reconnecting}</span>
    </div>
  {/if}

  <RulesModal />
  <SettingsModal />
  <AboutModal />
  <ProfileModal />
  <MusicPlayer />
  <ToastHost />
</main>

<style>
  .app-root {
    position: relative;
    width: 100%;
    height: 100dvh;
    min-height: 100%;
    overflow: hidden;
    background: #070a08;
    color: var(--cream);
  }
  .reconnect-banner {
    position: absolute;
    z-index: 150;
    top: calc(12px + env(safe-area-inset-top, 0px));
    left: 50%;
    transform: translateX(-50%);
    display: inline-flex;
    align-items: center;
    gap: 9px;
    max-width: calc(100% - 24px);
    padding: 10px 16px;
    border: 1px solid rgba(255, 203, 130, 0.5);
    border-radius: 99px;
    background: linear-gradient(160deg, rgba(64, 46, 25, 0.98), rgba(28, 23, 16, 0.98));
    color: #ffe2b5;
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.5);
    font-family: var(--font-label);
    font-size: 12px;
    font-weight: 500;
    letter-spacing: 0.055em;
    line-height: 1.25;
    white-space: nowrap;
    animation: toast-in 0.25s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }
  .reconnect-banner .spinner {
    width: 15px;
    height: 15px;
  }
  @keyframes toast-in {
    from { opacity: 0; transform: translate(-50%, -12px) scale(0.97); }
    to { opacity: 1; transform: translate(-50%, 0) scale(1); }
  }
</style>
