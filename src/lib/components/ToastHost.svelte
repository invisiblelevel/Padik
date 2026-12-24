<script lang="ts">
  import Icon from './Icon.svelte';
  import { app } from '../state.svelte';

  const icon = $derived(
    app.toast?.kind === 'error' ? 'info' : app.toast?.kind === 'luck' ? 'sparkles' : app.toast?.kind === 'success' ? 'check' : 'info',
  );
</script>

{#if app.toast}
  <div class="toast-wrap" role="status" aria-live="polite">
    {#key app.toast.id}
      <div class="toast toast-{app.toast.kind}">
        <span class="toast-icon"><Icon name={icon} size={18} /></span>
        <span class="toast-text">{app.toast.text}</span>
        <button class="toast-close" type="button" onclick={() => app.dismissToast()} aria-label={app.language === 'ru' ? 'Закрыть уведомление' : 'Dismiss notification'}>
          <Icon name="close" size={15} />
        </button>
      </div>
    {/key}
  </div>
{/if}

<style>
  .toast-wrap {
    position: absolute;
    z-index: 200;
    top: calc(16px + env(safe-area-inset-top, 0px));
    left: 50%;
    transform: translateX(-50%);
    width: min(470px, calc(100% - 24px));
    display: flex;
    justify-content: center;
    pointer-events: none;
  }
  .toast {
    display: flex;
    align-items: flex-start;
    gap: 9px;
    max-width: 100%;
    padding: 10px 10px 10px 11px;
    border: 1px solid rgba(244, 223, 189, 0.22);
    border-radius: 12px;
    background: linear-gradient(160deg, rgba(27, 34, 29, 0.98), rgba(14, 19, 16, 0.98));
    color: #e5d7c1;
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.55), inset 0 1px 0 rgba(255, 255, 255, 0.06);
    font-size: 12.5px;
    line-height: 1.45;
    pointer-events: auto;
    animation: toast-in 0.28s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }
  .toast-error { border-color: rgba(221, 102, 90, 0.45); background: linear-gradient(160deg, rgba(58, 29, 25, 0.98), rgba(27, 18, 16, 0.98)); color: #ffcfc6; }
  .toast-error .toast-icon { color: #ff9d8d; background: rgba(221, 102, 90, 0.15); }
  .toast-success { border-color: rgba(139, 187, 148, 0.35); }
  .toast-success .toast-icon { color: #acd5b2; background: rgba(97, 148, 107, 0.16); }
  .toast-luck { border-color: rgba(255, 203, 129, 0.55); color: #ffe1b2; background: linear-gradient(160deg, rgba(65, 46, 24, 0.98), rgba(29, 23, 15, 0.98)); }
  .toast-luck .toast-icon { color: #ffd593; background: rgba(231, 165, 77, 0.16); }
  .toast-icon { flex: 0 0 auto; display: grid; place-items: center; width: 28px; height: 28px; border-radius: 50%; background: rgba(255, 255, 255, 0.06); color: #e2bf8a; }
  .toast-text { flex: 1; min-width: 0; padding-top: 3px; overflow-wrap: anywhere; }
  .toast-close { flex: 0 0 auto; display: grid; place-items: center; width: 26px; height: 26px; margin-top: 0; padding: 0; border: 0; border-radius: 50%; background: transparent; color: #968d7c; }
  .toast-close:hover { background: rgba(255, 255, 255, 0.08); color: #fff0d8; }

  @keyframes toast-in {
    from { opacity: 0; transform: translateY(-12px) scale(0.97); }
    to { opacity: 1; transform: translateY(0) scale(1); }
  }
</style>
