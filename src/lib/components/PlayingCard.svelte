<script lang="ts">
  import type { Card } from '../types';
  import { cardAria, cardLabel, isRedCard, rankLabel, suitSymbol } from '../format';
  import { app } from '../state.svelte';

  let {
    card = null,
    faceDown = false,
    selected = false,
    interactive = false,
    disabled = false,
    dimmed = false,
    size = 'md',
    width,
    delay = 0,
    label,
    onclick,
    onpointerdown,
    slotIndex,
  }: {
    card?: Card | null;
    faceDown?: boolean;
    selected?: boolean;
    interactive?: boolean;
    disabled?: boolean;
    dimmed?: boolean;
    size?: 'xs' | 'sm' | 'md' | 'lg' | 'xl';
    width?: number;
    delay?: number;
    label?: string;
    onclick?: () => void;
    onpointerdown?: (event: PointerEvent) => void;
    slotIndex?: number;
  } = $props();

  const pipLayouts: Record<number, [number, number][]> = {
    2: [[2, 1], [2, 4]],
    3: [[2, 1], [2, 2.5], [2, 4]],
    4: [[1, 1], [3, 1], [1, 4], [3, 4]],
    5: [[1, 1], [3, 1], [2, 2.5], [1, 4], [3, 4]],
    6: [[1, 1], [3, 1], [1, 2.5], [3, 2.5], [1, 4], [3, 4]],
    7: [[1, 1], [3, 1], [2, 1.7], [1, 2.5], [3, 2.5], [1, 4], [3, 4]],
    8: [[1, 1], [3, 1], [2, 1.7], [1, 2.5], [3, 2.5], [2, 3.3], [1, 4], [3, 4]],
    9: [[1, 1], [3, 1], [1, 2.1], [3, 2.1], [2, 2.5], [1, 3.1], [3, 3.1], [1, 4], [3, 4]],
    10: [[1, 1], [3, 1], [2, 1.4], [1, 2.15], [3, 2.15], [1, 3.2], [3, 3.2], [2, 3.65], [1, 4], [3, 4]],
  };

  const isJoker = $derived(card?.joker ?? false);
  const red = $derived(card ? isRedCard(card) : false);
  const accessibleLabel = $derived(
    label ?? (faceDown || !card
      ? (app.language === 'ru' ? 'Закрытая карта' : 'Face-down card')
      : `${cardAria(card, app.language)}, ${cardLabel(card)}`),
  );
  const isCourt = $derived(!!card && !card.joker && card.rank >= 11 && card.rank <= 13);
  const isAce = $derived(!!card && !card.joker && card.rank === 14);
  const pips = $derived(card && !card.joker ? pipLayouts[card.rank] ?? null : null);
  const style = $derived(`${width ? `--cw:${width}px;` : ''}--delay:${delay};`);
</script>

<button
  type="button"
  class="playing-card size-{size}"
  class:red
  class:joker={isJoker}
  class:back={faceDown}
  class:suit-diamonds={!faceDown && !isJoker && card?.suit === 'diamonds'}
  class:suit-clubs={!faceDown && !isJoker && card?.suit === 'clubs'}
  class:selected
  class:interactive
  class:disabled
  class:dimmed
  tabindex={interactive ? 0 : -1}
  aria-label={accessibleLabel}
  aria-pressed={interactive ? selected : undefined}
  aria-hidden={!interactive ? 'true' : undefined}
  disabled={interactive && disabled}
  onclick={() => {
    if (interactive && !disabled) onclick?.();
  }}
  onpointerdown={(event) => {
    if (interactive && !disabled) onpointerdown?.(event);
  }}
  style={style}
  data-card={card?.id ?? ''}
  data-slot={slotIndex}
>
  {#if faceDown || !card}
    <span class="card-back" aria-hidden="true">
      <span class="back-frame"></span>
      <span class="back-medallion">♠</span>
      <span class="back-corner tl"></span>
      <span class="back-corner br"></span>
    </span>
  {:else}
    <span class="face" aria-hidden="true">
      <span class="corner tl">
        <b>{isJoker ? '★' : rankLabel(card.rank)}</b>
        <i>{isJoker ? '★' : suitSymbol(card.suit)}</i>
      </span>
      <span class="corner br">
        <b>{isJoker ? '★' : rankLabel(card.rank)}</b>
        <i>{isJoker ? '★' : suitSymbol(card.suit)}</i>
      </span>

      {#if isJoker}
        <span class="joker-center">
          <span class="joker-stars">★</span>
          <span class="joker-word">JOKER</span>
        </span>
      {:else if isAce}
        <span class="ace-center">
          <span class="ace-halo"></span>
          <span class="ace-suit">{suitSymbol(card.suit)}</span>
        </span>
      {:else if isCourt}
        <span class="court-center">
          <span class="court-crown">♛</span>
          <span class="court-letter">{rankLabel(card.rank)}</span>
          <span class="court-suit">{suitSymbol(card.suit)}</span>
          <span class="court-rule"></span>
        </span>
      {:else if pips}
        <span class="pips">
          {#each pips as [col, row], i}
            <span class="pip" class:flip={row > 2.5 && i % 2 === 1} style={`grid-column:${col}; grid-row:${row};`}>
              {suitSymbol(card.suit)}
            </span>
          {/each}
        </span>
      {:else}
        <span class="big-center">{suitSymbol(card.suit)}</span>
      {/if}
      <span class="face-sheen"></span>
    </span>
  {/if}
</button>

<style>
  .playing-card {
    --cw: var(--card-w, 68px);
    --card-unit: calc(var(--cw) * var(--card-ratio, 1));
    position: relative;
    display: block;
    flex: 0 0 auto;
    width: var(--card-unit);
    height: calc(var(--card-unit) * 1.42);
    min-width: 0;
    padding: 0;
    border: 0;
    border-radius: calc(var(--card-unit) * 0.095);
    background: transparent;
    color: #171b18;
    box-shadow:
      0 calc(var(--card-unit) * 0.035) calc(var(--card-unit) * 0.075) rgba(0, 0, 0, 0.3),
      0 calc(var(--card-unit) * 0.14) calc(var(--card-unit) * 0.25) rgba(0, 0, 0, 0.3);
    transition:
      transform 0.18s cubic-bezier(0.2, 0.8, 0.2, 1),
      box-shadow 0.18s ease,
      filter 0.18s ease,
      opacity 0.18s ease;
    animation: card-in 0.38s cubic-bezier(0.2, 0.8, 0.2, 1) both;
    animation-delay: calc(var(--delay, 0) * 26ms);
    cursor: default;
    -webkit-user-select: none;
    user-select: none;
    isolation: isolate;
    -webkit-tap-highlight-color: transparent;
  }
  .size-xs { --cw: 32px; }
  .size-sm { --cw: 44px; }
  .size-md { --cw: 68px; }
  .size-lg { --cw: 80px; }
  .size-xl { --cw: 96px; }

  .playing-card.interactive {
    cursor: pointer;
    touch-action: none;
  }
  .playing-card.interactive:hover:not(.disabled) {
    transform: translateY(-5px);
    box-shadow:
      0 calc(var(--card-unit) * 0.05) calc(var(--card-unit) * 0.1) rgba(0, 0, 0, 0.36),
      0 calc(var(--card-unit) * 0.2) calc(var(--card-unit) * 0.32) rgba(0, 0, 0, 0.42);
    z-index: 4;
  }
  .playing-card.selected {
    transform: translateY(calc(var(--card-unit) * -0.22));
    box-shadow:
      0 0 0 2px var(--amber-light),
      0 0 0 5px rgba(231, 165, 77, 0.18),
      0 calc(var(--card-unit) * 0.25) calc(var(--card-unit) * 0.34) rgba(0, 0, 0, 0.5);
    z-index: 6;
  }
  .playing-card.selected:hover:not(.disabled) {
    transform: translateY(calc(var(--card-unit) * -0.25));
  }
  .playing-card.disabled {
    cursor: not-allowed;
    opacity: 0.42;
    filter: saturate(0.55);
  }
  .playing-card.dimmed:not(.disabled) {
    opacity: 0.45;
    filter: saturate(0.5) brightness(0.8);
  }
  .playing-card:focus-visible {
    outline: 2px solid var(--amber-light);
    outline-offset: 4px;
    z-index: 7;
  }

  .face {
    position: absolute;
    inset: 0;
    overflow: hidden;
    border: 1px solid #d9cdb7;
    border-radius: inherit;
    background:
      linear-gradient(102deg, transparent 0 34%, rgba(255, 255, 255, 0.3) 42%, transparent 51%),
      repeating-linear-gradient(3deg, rgba(88, 71, 47, 0.035) 0 1px, transparent 1px 4px),
      radial-gradient(ellipse at 28% 12%, #fffdf5 0%, #f5ecd8 48%, #e7d9c0 100%);
    box-shadow:
      inset 0 0 0 1px rgba(255, 255, 255, 0.55),
      inset 0 calc(var(--card-unit) * -0.06) calc(var(--card-unit) * 0.14) rgba(115, 88, 52, 0.13);
    display: block;
  }
  .face-sheen {
    position: absolute;
    inset: 0;
    background: linear-gradient(112deg, rgba(255, 255, 255, 0.2) 0%, transparent 26%, transparent 76%, rgba(80, 48, 18, 0.06) 100%);
    pointer-events: none;
  }
  .playing-card.red .face {
    color: #b02f2a;
  }
  /* Four-colour deck: diamonds are blue, clubs are green. At hand size this
     makes the suit readable instantly, without squinting at pip silhouettes. */
  .playing-card.suit-diamonds .face {
    color: #1d5a9e;
  }
  .playing-card:not(.red):not(.joker) .face {
    color: #101f18;
  }
  .playing-card.suit-clubs .face {
    color: #14684a;
  }
  .playing-card.joker .face {
    color: #9a5a17;
    background:
      radial-gradient(ellipse at 26% 10%, #fff9e9 0%, #f5e9d1 46%, #e5cda8 100%);
  }

  .corner {
    position: absolute;
    top: 5.5%;
    left: 7%;
    z-index: 2;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.02em;
    color: inherit;
    font-family: Georgia, 'Times New Roman', serif;
    font-weight: 700;
    line-height: 0.88;
    letter-spacing: -0.04em;
    text-align: center;
  }
  .corner b {
    font-size: calc(var(--card-unit) * 0.27);
    font-weight: 700;
  }
  .corner i {
    font-style: normal;
    font-size: calc(var(--card-unit) * 0.205);
    line-height: 1.05;
    letter-spacing: 0;
  }
  .corner.br {
    top: auto;
    left: auto;
    bottom: 5.5%;
    right: 7%;
    transform: rotate(180deg);
  }

  .pips {
    position: absolute;
    inset: 15% 10% 12% 15%;
    display: grid;
    grid-template-columns: 1fr 1fr 1fr;
    grid-template-rows: 1fr 1fr 1fr 1fr 1fr;
    align-items: center;
    justify-items: center;
    pointer-events: none;
  }
  .pip {
    display: grid;
    place-items: center;
    font-family: Georgia, 'Times New Roman', serif;
    font-size: calc(var(--card-unit) * 0.255);
    line-height: 1;
  }
  .pip.flip {
    transform: rotate(180deg);
  }

  .ace-center {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
  }
  .ace-halo {
    position: absolute;
    width: 61%;
    aspect-ratio: 1;
    border-radius: 50%;
    border: 1px solid currentColor;
    opacity: 0.14;
    box-shadow: 0 0 0 4px rgba(178, 124, 48, 0.05), inset 0 0 0 4px rgba(178, 124, 48, 0.04);
  }
  .ace-suit {
    position: relative;
    font-family: Georgia, 'Times New Roman', serif;
    font-size: calc(var(--card-unit) * 0.58);
    line-height: 1;
    transform: translateY(1%);
    text-shadow: 0 1px 0 rgba(255, 255, 255, 0.45);
  }

  .court-center {
    position: absolute;
    inset: 13% 14% 13% 17%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0;
    border: 1px solid currentColor;
    border-radius: calc(var(--card-unit) * 0.04);
    background:
      repeating-linear-gradient(45deg, transparent 0 4px, currentColor 4px 4.7px, transparent 4.7px 9px),
      linear-gradient(160deg, rgba(255, 250, 236, 0.8), rgba(234, 210, 170, 0.35));
    background-size: 7px 7px, auto;
    opacity: 0.92;
    box-shadow: inset 0 0 0 2px rgba(255, 251, 237, 0.65);
  }
  .court-center::before {
    content: '';
    position: absolute;
    inset: 11%;
    border-radius: calc(var(--card-unit) * 0.03);
    background: linear-gradient(160deg, #f9f0df 0%, #e9d5b3 100%);
    box-shadow: 0 1px 2px rgba(66, 45, 20, 0.18);
    z-index: -1;
  }
  .court-crown {
    font-family: Georgia, 'Times New Roman', serif;
    font-size: calc(var(--card-unit) * 0.19);
    line-height: 0.9;
    opacity: 0.8;
  }
  .court-letter {
    font-family: Georgia, 'Times New Roman', serif;
    font-size: calc(var(--card-unit) * 0.37);
    font-weight: 700;
    line-height: 1;
    letter-spacing: -0.06em;
  }
  .court-suit {
    font-family: Georgia, 'Times New Roman', serif;
    font-size: calc(var(--card-unit) * 0.18);
    line-height: 1;
  }
  .court-rule {
    width: 32%;
    height: 1px;
    margin-top: 3%;
    background: currentColor;
    opacity: 0.35;
  }

  .joker-center {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2%;
  }
  .joker-stars {
    font-family: Georgia, 'Times New Roman', serif;
    font-size: calc(var(--card-unit) * 0.5);
    line-height: 1;
    color: #b0641c;
    text-shadow: 0 0 14px rgba(231, 165, 77, 0.45);
  }
  .joker-word {
    font-family: var(--font-label);
    font-size: calc(var(--card-unit) * 0.135);
    font-weight: 700;
    letter-spacing: 0.16em;
    color: #7b4514;
  }
  .big-center {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-family: Georgia, 'Times New Roman', serif;
    font-size: calc(var(--card-unit) * 0.55);
    line-height: 1;
  }

  /* Back of the card */
  .card-back {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    overflow: hidden;
    border: 1px solid #c6934d;
    border-radius: inherit;
    background-color: #1b3027;
    background-image:
      repeating-linear-gradient(45deg, transparent 0 5px, rgba(231, 174, 95, 0.35) 5px 6px, transparent 6px 11px),
      repeating-linear-gradient(-45deg, transparent 0 5px, rgba(231, 174, 95, 0.22) 5px 6px, transparent 6px 11px),
      radial-gradient(ellipse at 35% 20%, rgba(86, 133, 108, 0.48), transparent 55%),
      linear-gradient(160deg, #294a3b, #12241c);
    box-shadow:
      inset 0 0 0 3px #1a2c23,
      inset 0 0 0 4px rgba(236, 187, 111, 0.5),
      inset 0 0 0 6px rgba(19, 40, 31, 0.9);
  }
  .back-frame {
    position: absolute;
    inset: 10%;
    border: 1px solid rgba(244, 196, 119, 0.4);
    border-radius: calc(var(--card-unit) * 0.045);
    background: rgba(15, 31, 24, 0.34);
    box-shadow: inset 0 0 0 2px rgba(13, 29, 22, 0.6);
  }
  .back-medallion {
    position: relative;
    z-index: 1;
    display: grid;
    place-items: center;
    width: 41%;
    aspect-ratio: 1;
    border-radius: 50%;
    border: 1px solid #e2b36d;
    background: radial-gradient(circle at 35% 28%, #4d6a54, #1b3227 68%);
    color: #f5d297;
    font-family: Georgia, 'Times New Roman', serif;
    font-size: calc(var(--card-unit) * 0.33);
    line-height: 1;
    box-shadow:
      0 0 0 3px rgba(20, 39, 30, 0.88),
      0 0 0 4px rgba(229, 181, 108, 0.5),
      0 3px 8px rgba(0, 0, 0, 0.35);
    text-shadow: 0 1px 1px rgba(0, 0, 0, 0.4);
  }
  .back-corner {
    position: absolute;
    width: 13%;
    aspect-ratio: 1;
    border-top: 1px solid rgba(244, 196, 119, 0.55);
    border-left: 1px solid rgba(244, 196, 119, 0.55);
    opacity: 0.8;
  }
  .back-corner.tl { top: 11%; left: 11%; }
  .back-corner.br { bottom: 11%; right: 11%; transform: rotate(180deg); }

  /* Tiny sizes: hide pips/courts details and show a strong single suit */
  .size-xs .pips,
  .size-xs .corner i,
  .size-xs .court-crown,
  .size-xs .court-rule,
  .size-xs .court-suit,
  .size-xs .joker-word,
  .size-xs .ace-halo,
  .size-sm .corner i,
  .size-sm .ace-halo,
  .size-sm .court-rule {
    display: none;
  }
  .size-xs .corner {
    top: 9%;
    left: 10%;
  }
  .size-xs .corner b {
    font-size: calc(var(--card-unit) * 0.35);
  }
  .size-xs .corner.br { top: auto; left: auto; bottom: 9%; right: 10%; }
  .size-xs .pips,
  .size-sm .pips {
    inset: 22% 19% 18% 22%;
    display: block;
  }
  .size-xs .pips .pip,
  .size-sm .pips .pip {
    display: none;
  }
  .size-xs .pips .pip:first-child,
  .size-sm .pips .pip:first-child {
    display: grid;
    position: absolute;
    inset: 0;
    font-size: calc(var(--card-unit) * 0.5);
  }
  .size-xs .pips::before,
  .size-sm .pips::before {
    display: none;
  }
  .size-xs .pips .pip:first-child {
    font-size: calc(var(--card-unit) * 0.55);
  }
  .size-xs .court-center,
  .size-sm .court-center {
    inset: 16% 19% 14% 24%;
    border: 1px solid currentColor;
    opacity: 0.75;
  }
  .size-xs .court-letter {
    font-size: calc(var(--card-unit) * 0.48);
  }
  .size-sm .court-letter {
    font-size: calc(var(--card-unit) * 0.38);
  }
  .size-xs .court-crown,
  .size-xs .court-suit {
    display: none;
  }
  .size-xs .joker-word { display: none; }
  .size-xs .joker-stars { font-size: calc(var(--card-unit) * 0.62); }

  @keyframes card-in {
    from {
      opacity: 0;
      transform: translateY(18px) rotate(-2deg) scale(0.95);
    }
    to {
      opacity: 1;
      transform: translateY(0) rotate(0) scale(1);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .playing-card {
      animation: none;
    }
  }
</style>
