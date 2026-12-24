<script lang="ts">
  import { app } from '../state.svelte';
  let { compact = false }: { compact?: boolean } = $props();
</script>

<div class="brand" class:compact aria-label={app.language === 'ru' ? 'Падик — карточный подъезд' : 'Padik — card games from the stairwell'}>
  <span class="brand-mark" aria-hidden="true">
    <span class="mark-card back"></span>
    <span class="mark-card front"><span>♠</span></span>
  </span>
  <span class="brand-copy">
    <strong>{app.language === 'ru' ? 'ПАДИК' : 'PADIK'}</strong>
    {#if !compact}<small>{app.language === 'ru' ? 'карты · двор · свои' : 'cards · yard · your crowd'}</small>{/if}
  </span>
</div>

<style>
  .brand {
    display: inline-flex;
    align-items: center;
    gap: 12px;
    color: var(--cream);
    user-select: none;
  }
  .brand-mark {
    position: relative;
    width: 42px;
    height: 46px;
    flex: 0 0 auto;
  }
  .mark-card {
    position: absolute;
    top: 2px;
    left: 8px;
    width: 28px;
    height: 39px;
    border-radius: 5px;
    display: grid;
    place-items: center;
    box-sizing: border-box;
  }
  .mark-card.back {
    background: #3d2a16;
    border: 1px solid #b7803d;
    transform: rotate(-14deg) translate(-5px, 2px);
    box-shadow: 0 5px 10px rgba(0, 0, 0, 0.4);
  }
  .mark-card.front {
    background: linear-gradient(160deg, #f6ead2, #d8c39d);
    border: 1px solid #f4e5c5;
    color: #1a1e1b;
    font-family: Georgia, 'Times New Roman', serif;
    font-size: 23px;
    line-height: 1;
    transform: rotate(7deg);
    box-shadow: 0 5px 12px rgba(0, 0, 0, 0.42);
  }
  .brand-copy {
    display: flex;
    flex-direction: column;
    gap: 2px;
    line-height: 1;
  }
  .brand-copy strong {
    font-family: var(--font-display);
    font-size: 23px;
    font-weight: 400;
    letter-spacing: 0.08em;
    color: #f6e9d3;
    text-shadow: 0 2px 14px rgba(0, 0, 0, 0.45);
  }
  .brand-copy small {
    font-family: var(--font-label);
    font-size: 9px;
    font-weight: 500;
    letter-spacing: 0.22em;
    text-transform: uppercase;
    color: var(--amber-300);
    opacity: 0.88;
  }
  .compact { gap: 9px; }
  .compact .brand-mark { width: 32px; height: 36px; }
  .compact .mark-card { width: 22px; height: 30px; left: 6px; border-radius: 4px; }
  .compact .mark-card.front { font-size: 18px; }
  .compact .brand-copy strong { font-size: 18px; }
</style>
