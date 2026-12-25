<script lang="ts">
  import { onDestroy } from 'svelte';
  import BrandMark from './BrandMark.svelte';
  import Icon from './Icon.svelte';
  import PlayingCard from './PlayingCard.svelte';
  import { app } from '../state.svelte';
  import { playSound } from '../sound';
  import { cardAria, isRedSuit, suitSymbol } from '../format';
  import { TABLE_IMAGES } from '../tables';
  import {
    canMove, canPick, cloneSpider, createSpider, dealStock, hasAnyMove, hasEmptyColumn, isWon,
    moveRun, type SpiderState, type SpiderSuits,
  } from '../solitaire';

  const ru = {
    back: 'В меню',
    kicker: 'Классический пасьянс',
    title: 'Паук',
    subtitle: '104 карты · 10 столбцов · 8 собраний',
    newGame: 'Новая игра',
    undo: 'Отменить',
    moves: 'Ходы',
    collected: 'Собрано',
    stock: 'Колода',
    dealAria: 'Сдать по одной карте в каждый столбец',
    suits: 'Сложность',
    suit1: '1 масть', suit2: '2 масти', suit4: '4 масти',
    suitsAria: 'Число мастей',
    settings: 'Настройки', help: 'Как играть',
    hintDefault: 'Кликни карту, затем столбец. Собирай последовательности от короля до туза одной масти.',
    hintEmpty: 'Нельзя сдавать: есть пустой столбец. Заполни его или отмени ход.',
    hintStockEmpty: 'Колода пуста. Осталось только собирать последовательности.',
    hintStuck: 'Ходов больше нет. Отмени ход или начни новую игру.',
    hintSelected: (name: string) => `${name} — выбран. Кликни подходящий столбец или другую карту.`,
    hintSelectInvalid: 'Эту группу нельзя перенести: нужна последовательность одной масти от старшей карты к младшей.',
    hintDropInvalid: 'Сюда нельзя положить эту карту: нужна карта на единицу старше или пустой столбец.',
    hintDealEmpty: 'Нельзя сдавать: есть пустой столбец.',
    hintDealNoStock: 'Колода пуста.',
    helpKicker: 'Справка', helpTitle: 'Паук: правила', helpClose: 'Понятно',
    helpIntro: 'Классический «Паук» на 104 картах. Цель — собрать восемь полных последовательностей от короля до туза одной масти.',
    helpItems: [
      ['Выбор карты', 'Кликни открытую карту или готовую последовательность одной масти — она подсветится. Затем кликни другой столбец.'],
      ['Перенос', 'Класть можно на карту на единицу старше, масть цели не важна. В пустой столбец можно положить любую карту или готовую последовательность.'],
      ['Колода', '«Сдать» добавляет по одной открытой карте в каждый столбец. Нельзя сдавать, пока есть пустой столбец.'],
      ['Победа', 'Когда в столбце соберётся K→A одной масти, последовательность исчезнет в собрание. Восемь собраний — победа.'],
    ],
    helpTip: 'Ошибся? «Отменить» возвращает предыдущий ход. Новую игру можно начать в любой момент.',
    foundationAria: (n: number) => `Собрано последовательностей: ${n} из 8`,
    emptyColumnAria: (n: number) => `Пустой столбец ${n}`,
    foundationTitle: 'Собранная последовательность',
    winKicker: 'Пасьянс окончен', winTitle: 'Паук повержен!',
    winText: (moves: number) => `Все восемь последовательностей собраны за ${moves} ходов. Красиво.`,
    winAgain: 'Ещё раз', winMenu: 'В меню',
    dealtEmptyBlocked: 'Сначала заполни пустой столбец.',
  };
  const en = {
    back: 'Main menu',
    kicker: 'Classic patience',
    title: 'Spider',
    subtitle: '104 cards · 10 columns · 8 completed runs',
    newGame: 'New game',
    undo: 'Undo',
    moves: 'Moves',
    collected: 'Done',
    stock: 'Stock',
    dealAria: 'Deal one card to every column',
    suits: 'Difficulty',
    suit1: '1 suit', suit2: '2 suits', suit4: '4 suits',
    suitsAria: 'Number of suits',
    settings: 'Settings', help: 'How to play',
    hintDefault: 'Click a card, then a column. Build sequences from king down to ace in one suit.',
    hintEmpty: 'No deals while a column is empty. Fill it or undo a move.',
    hintStockEmpty: 'The stock is empty. All that is left is building sequences.',
    hintStuck: 'No moves left. Undo a move or start a new game.',
    hintSelected: (name: string) => `${name} selected. Click a valid column or another card.`,
    hintSelectInvalid: 'That block cannot move: it must be a descending same-suit run.',
    hintDropInvalid: 'That card cannot go there: place it on the next higher rank or an empty column.',
    hintDealEmpty: 'No deals while a column is empty.',
    hintDealNoStock: 'The stock is empty.',
    helpKicker: 'Reference', helpTitle: 'Spider rules', helpClose: 'Got it',
    helpIntro: 'Classic Spider on 104 cards. The goal is to build eight complete runs from king down to ace, each in one suit.',
    helpItems: [
      ['Pick a card', 'Click a face-up card or a ready same-suit run — it lights up. Then click another column.'],
      ['Move it', 'Place it on a card exactly one rank higher; the target suit does not matter. Any card or valid run can go into an empty column.'],
      ['Stock', '“Deal” adds one face-up card to each column. You cannot deal while any column is empty.'],
      ['Win', 'A K→A same-suit run at the bottom of a column disappears into the foundations. Eight completed runs win the game.'],
    ],
    helpTip: 'Mistake? “Undo” brings back the previous move. You can start a new game at any time.',
    foundationAria: (n: number) => `Completed runs: ${n} of 8`,
    emptyColumnAria: (n: number) => `Empty column ${n}`,
    foundationTitle: 'Completed run',
    winKicker: 'Patience complete', winTitle: 'Spider defeated!',
    winText: (moves: number) => `All eight runs are built in ${moves} moves. Beautiful.`,
    winAgain: 'Play again', winMenu: 'Main menu',
    dealtEmptyBlocked: 'Fill the empty column first.',
  };
  const S = $derived(app.language === 'ru' ? ru : en);
  const tableBg = $derived(TABLE_IMAGES[app.activeTableTheme]);
  const DIFFICULTIES: SpiderSuits[] = [1, 2, 4];

  function loadDifficulty(): SpiderSuits {
    if (typeof window === 'undefined') return 1;
    try {
      const value = Number(window.localStorage.getItem('padik.solitaire.difficulty'));
      return value === 2 || value === 4 ? value : 1;
    } catch {
      return 1;
    }
  }
  function saveDifficulty(value: SpiderSuits) {
    try {
      window.localStorage.setItem('padik.solitaire.difficulty', String(value));
    } catch {
      // ignore restricted storage
    }
  }

  let game = $state<SpiderState>(createSpider(loadDifficulty()));
  let history = $state<SpiderState[]>([]);
  let selected = $state<{ col: number; index: number } | null>(null);
  let helpOpen = $state(false);
  let flash = $state<string | null>(null);
  let flashTimer: ReturnType<typeof setTimeout> | null = null;

  const won = $derived(isWon(game));
  const emptyColumn = $derived(hasEmptyColumn(game));
  const stuck = $derived(!won && !hasAnyMove(game));
  const selectedLabel = $derived(selected ? cardAria(game.columns[selected.col]?.[selected.index], app.language) : '');
  const chosenRun = $derived(selected ? game.columns[selected.col].slice(selected.index) : []);

  const layout = $derived.by(() => game.columns.map((column) => {
    let down = 0;
    let up = 0;
    const cards = column.map((card) => {
      const top = `calc(${down} * var(--sol-down-step) + ${up} * var(--sol-up-step))`;
      if (card.up) up += 1;
      else down += 1;
      return { card, top };
    });
    const lastTop = cards.length ? cards[cards.length - 1].top : '0px';
    const height = cards.length ? `calc(${lastTop} + var(--sol-card-h))` : 'var(--sol-card-h)';
    return { cards, height };
  }));

  const validTargets = $derived.by(() => {
    const targets = new Set<number>();
    if (!selected || won) return targets;
    for (let col = 0; col < game.columns.length; col++) {
      if (col !== selected.col && canMove(game, selected.col, selected.index, col)) targets.add(col);
    }
    return targets;
  });

  const hintText = $derived.by(() => {
    if (flash) return flash;
    if (won) return '';
    if (selected) return S.hintSelected(selectedLabel);
    if (game.stock.length >= 10 && emptyColumn) return S.hintEmpty;
    if (stuck) return S.hintStuck;
    if (game.stock.length === 0) return S.hintStockEmpty;
    return S.hintDefault;
  });

  function flashMessage(message: string) {
    flash = message;
    if (flashTimer) clearTimeout(flashTimer);
    flashTimer = setTimeout(() => {
      if (flash === message) flash = null;
    }, 2800);
  }

  function startNew(difficulty: SpiderSuits = game.difficulty) {
    game = createSpider(difficulty);
    history = [];
    selected = null;
    flash = null;
    helpOpen = false;
    saveDifficulty(difficulty);
    playSound('deal');
  }

  function undo() {
    if (history.length === 0) return;
    const previous = history[history.length - 1];
    history = history.slice(0, -1);
    game = cloneSpider(previous);
    selected = null;
    flash = null;
    playSound('select');
  }

  function trySelect(col: number, index: number) {
    if (!canPick(game, col, index)) {
      flashMessage(S.hintSelectInvalid);
      playSound('error');
      return;
    }
    selected = { col, index };
    flash = null;
    playSound('select');
  }

  function onCardClick(col: number, index: number) {
    if (won || helpOpen) return;
    if (!selected) {
      trySelect(col, index);
      return;
    }
    if (selected.col === col) {
      if (selected.index === index) {
        selected = null;
        playSound('click');
      } else {
        trySelect(col, index);
      }
      return;
    }
    moveTo(col);
  }

  function moveTo(toCol: number) {
    if (!selected || won || helpOpen) return;
    const from = selected.col;
    const index = selected.index;
    const before = cloneSpider(game);
    if (moveRun(game, from, index, toCol)) {
      history = [...history.slice(-249), before];
      selected = null;
      flash = null;
      playSound('deal');
      if (isWon(game)) playSound('win');
    } else {
      flashMessage(S.hintDropInvalid);
      playSound('error');
    }
  }

  function onEmptyColumn(col: number) {
    if (won || helpOpen) return;
    if (selected) moveTo(col);
  }

  function onDeal() {
    if (won || helpOpen) return;
    if (game.stock.length < 10) {
      flashMessage(S.hintDealNoStock);
      return;
    }
    if (emptyColumn) {
      flashMessage(S.hintDealEmpty);
      playSound('error');
      return;
    }
    const before = cloneSpider(game);
    if (dealStock(game)) {
      history = [...history.slice(-249), before];
      selected = null;
      flash = null;
      playSound('deal');
      if (isWon(game)) playSound('win');
    }
  }

  function onStockKey(event: KeyboardEvent) {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      onDeal();
    }
  }

  onDestroy(() => {
    if (flashTimer) clearTimeout(flashTimer);
  });
</script>

<svelte:window onkeydown={(event) => { if (event.key === 'Escape' && helpOpen) helpOpen = false; }} />

<section class="sol-screen">
  <header class="sol-header">
    <div class="sol-brand"><BrandMark compact /></div>
    <div class="sol-heading">
      <span>{S.kicker}</span>
      <h1>{S.title}</h1>
    </div>
    <div class="sol-head-actions">
      <button class="sol-icon-btn" type="button" onclick={() => { helpOpen = true; playSound('click'); }} aria-label={S.help} title={S.help}><Icon name="info" size={18} /></button>
      <button class="sol-icon-btn" type="button" onclick={() => app.openSettings()} aria-label={S.settings} title={S.settings}><Icon name="settings" size={18} /></button>
      <button class="sol-icon-btn sol-back-btn" type="button" onclick={() => app.backToMenu()}><Icon name="arrow-left" size={17} /><span>{S.back}</span></button>
    </div>
  </header>

  <div class="sol-toolbar" role="toolbar" aria-label={S.title}>
    <div class="sol-tool-group">
      <button class="btn btn-primary btn-sm winbtn" type="button" onclick={() => startNew(game.difficulty)}><Icon name="cards" size={15} /> {S.newGame}</button>
      <button class="btn btn-secondary btn-sm winbtn" type="button" onclick={undo} disabled={history.length === 0}><Icon name="refresh" size={14} /> {S.undo}</button>
    </div>
    <div class="sol-difficulty" role="group" aria-label={S.suitsAria}>
      <span>{S.suits}:</span>
      {#each DIFFICULTIES as difficulty}
        <button
          class="winbtn suit-btn"
          class:selected={game.difficulty === difficulty}
          type="button"
          aria-pressed={game.difficulty === difficulty}
          onclick={() => { if (game.difficulty !== difficulty || won) startNew(difficulty); }}
        >{difficulty === 1 ? S.suit1 : difficulty === 2 ? S.suit2 : S.suit4}</button>
      {/each}
    </div>
    <div class="sol-counts">
      <span>{S.moves}: <b>{game.moves}</b></span>
      <span>{S.collected}: <b>{game.completedSuits.length}/8</b></span>
    </div>
  </div>

  <div class="sol-play" aria-label={S.subtitle}>
    <img class="sol-table-photo" src={tableBg} alt="" draggable="false" />
    <div class="sol-table-veil" aria-hidden="true"></div>
    <div class="sol-play-scroll">
      <div class="sol-toprow">
      <div class="sol-stock-area">
        <div
          class="sol-stock-btn"
          class:dim={game.stock.length < 10}
          role="button"
          tabindex="0"
          aria-label={`${S.dealAria}. ${game.stock.length} ${app.language === 'ru' ? 'карт осталось' : 'cards left'}`}
          aria-disabled={game.stock.length < 10}
          onclick={onDeal}
          onkeydown={onStockKey}
        >
          {#if game.stock.length > 0}
            <span class="stock-layer under"><PlayingCard faceDown={true} interactive={false} /></span>
            <span class="stock-layer top"><PlayingCard faceDown={true} interactive={false} /></span>
            <span class="stock-badge">{game.stock.length}</span>
          {:else}
            <span class="stock-empty-slot"></span>
          {/if}
        </div>
        <span class="sol-stock-label">{S.stock} · {app.language === 'ru' ? 'Сдать' : 'Deal'}</span>
      </div>
      <div class="sol-foundations" role="group" aria-label={S.foundationAria(game.completedSuits.length)}>
        {#each Array(8) as _, index}
          {@const suit = game.completedSuits[index]}
          <span class="sol-found" class:filled={!!suit} class:red={suit ? isRedSuit(suit) : false} title={suit ? S.foundationTitle : ''} aria-label={suit ? S.foundationTitle : undefined}>
            {#if suit}<b>{suitSymbol(suit)}</b><small>K→A</small>{/if}
          </span>
        {/each}
      </div>
      </div>

      <div class="sol-board-scroll">
        <div class="sol-board">
        {#each layout as column, colIndex (colIndex)}
          <div
            class="sol-column"
            class:can-drop={validTargets.has(colIndex)}
            data-col={colIndex}
            style={`height:${column.height}`}
          >
            {#each column.cards as item, rowIndex (item.card.id)}
              <div class="sol-card" class:picked={!!selected && selected.col === colIndex && rowIndex >= selected.index} style={`top:${item.top}`}>
                <PlayingCard
                  card={item.card}
                  faceDown={!item.card.up}
                  interactive={item.card.up}
                  onclick={() => onCardClick(colIndex, rowIndex)}
                  label={cardAria(item.card, app.language)}
                />
              </div>
            {/each}
            {#if column.cards.length === 0}
              <button class="sol-empty-slot" type="button" onclick={() => onEmptyColumn(colIndex)} aria-label={S.emptyColumnAria(colIndex + 1)}></button>
            {/if}
          </div>
        {/each}
        </div>
      </div>
    </div>
  </div>

  <footer class="sol-foot">
    <div class="sol-hint" aria-live="polite"><Icon name="info" size={14} /><span>{hintText}</span></div>
    {#if chosenRun.length > 0}<span class="sol-choice-count">{chosenRun.length} {app.language === 'ru' ? 'карт(ы)' : 'card(s)'}</span>{/if}
  </footer>

  {#if won}
    <div class="overlay sol-win-overlay" role="dialog" aria-modal="true" aria-labelledby="sol-win-title">
      <div class="modal-card sol-win-card">
        <div class="sol-win-seal" aria-hidden="true">♠</div>
        <div class="eyebrow">{S.winKicker}</div>
        <h2 id="sol-win-title">{S.winTitle}</h2>
        <p>{S.winText(game.moves)}</p>
        <div class="sol-win-actions">
          <button class="btn btn-primary" type="button" onclick={() => startNew(game.difficulty)}><Icon name="refresh" size={17} /> {S.winAgain}</button>
          <button class="btn btn-secondary" type="button" onclick={() => app.backToMenu()}><Icon name="arrow-left" size={17} /> {S.winMenu}</button>
        </div>
      </div>
    </div>
  {/if}

  {#if helpOpen}
    <div class="overlay sol-help-overlay" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) helpOpen = false; }}>
      <div class="modal-card sol-help-card" role="dialog" aria-modal="true" aria-labelledby="sol-help-title">
        <div class="modal-head">
          <div><div class="eyebrow">{S.helpKicker}</div><h2 class="modal-title" id="sol-help-title">{S.helpTitle}</h2></div>
          <button class="modal-close" type="button" onclick={() => (helpOpen = false)} aria-label={S.helpClose}><Icon name="close" size={19} /></button>
        </div>
        <p class="sol-help-intro">{S.helpIntro}</p>
        <div class="sol-help-list">
          {#each S.helpItems as item}
            <div><b>{item[0]}</b><p>{item[1]}</p></div>
          {/each}
        </div>
        <p class="sol-help-tip">{S.helpTip}</p>
        <div class="sol-help-actions"><button class="btn btn-primary" type="button" onclick={() => (helpOpen = false)}>{S.helpClose}</button></div>
      </div>
    </div>
  {/if}
</section>

<style>
  .sol-screen {
    --ck: var(--card-ratio, 1);
    --sol-w: clamp(30px, 6.55vw, 88px);
    --sol-card-h: calc(var(--sol-w) * var(--ck) * 1.42);
    --sol-cw: calc(var(--sol-w) * var(--ck));
    --sol-gap: clamp(2px, 0.55vw, 9px);
    --sol-up-step: calc(var(--sol-card-h) * 0.27);
    --sol-down-step: calc(var(--sol-card-h) * 0.155);
    position: relative;
    height: 100%;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    isolation: isolate;
    color: var(--cream);
    background:
      radial-gradient(ellipse at 50% -8%, rgba(231, 165, 77, 0.10), transparent 44%),
      radial-gradient(ellipse at 50% 35%, #1b211b 0%, #0d110d 68%, #070a07 100%);
    font-family: var(--font-body);
  }
  .sol-screen :global(.playing-card) { --cw: var(--sol-w); }
  .sol-header { flex: 0 0 auto; display: flex; align-items: center; gap: 13px; padding: calc(10px + var(--safe-top)) calc(18px + var(--safe-right)) 7px calc(18px + var(--safe-left)); }
  .sol-brand { opacity: 0.92; }
  .sol-brand :global(.brand-copy small) { display: none; }
  .sol-brand :global(.brand-copy strong) { font-size: 20px; }
  .sol-heading { display: flex; flex-direction: column; gap: 2px; min-width: 0; margin-left: 4px; border-left: 1px solid var(--line); padding-left: 13px; }
  .sol-heading span { color: var(--amber); font-family: var(--font-label); font-size: 9px; font-weight: 500; letter-spacing: 0.16em; text-transform: uppercase; line-height: 1.2; white-space: nowrap; }
  .sol-heading h1 { margin: 0; color: #f7e5c7; font-family: var(--font-display); font-size: clamp(23px, 2.4vw, 31px); font-weight: 400; line-height: 1.02; letter-spacing: 0.015em; }
  .sol-head-actions { margin-left: auto; display: flex; align-items: center; gap: 6px; flex: 0 0 auto; }
  .sol-icon-btn { display: inline-flex; align-items: center; justify-content: center; gap: 6px; min-width: 36px; height: 36px; padding: 0 9px; border: 1px solid var(--line); border-radius: 999px; background: rgba(8, 12, 9, 0.45); color: var(--cream-soft); font-family: var(--font-label); font-size: 10px; font-weight: 500; letter-spacing: 0.06em; text-transform: uppercase; backdrop-filter: blur(8px); transition: background 0.15s ease, color 0.15s ease, border-color 0.15s ease; }
  .sol-icon-btn:hover { background: rgba(255, 244, 222, 0.09); border-color: rgba(255, 208, 140, 0.42); color: #fff1d8; }
  .sol-back-btn { padding: 0 12px; color: #e9cfaa; gap: 5px; }
  .sol-back-btn span { line-height: 1; }
  .sol-icon-btn:focus-visible, .suit-btn:focus-visible, .sol-stock-btn:focus-visible, .sol-empty-slot:focus-visible { outline: 2px solid var(--amber-light); outline-offset: 2px; }

  .sol-toolbar { flex: 0 0 auto; display: flex; flex-wrap: wrap; align-items: center; gap: 7px 11px; margin: 0 calc(18px + var(--safe-right)) 9px calc(18px + var(--safe-left)); }
  .sol-tool-group { display: flex; align-items: center; flex-wrap: wrap; gap: 6px; }
  .sol-tool-group .btn { min-height: 35px; padding: 0 13px; font-size: 10.5px; letter-spacing: 0.045em; border-radius: 10px; gap: 6px; }
  .sol-tool-group .btn:disabled { opacity: 0.4; cursor: default; }
  .sol-difficulty { display: inline-flex; align-items: center; gap: 1px; padding: 3px; border: 1px solid var(--line); border-radius: 999px; background: rgba(7, 11, 8, 0.42); backdrop-filter: blur(8px); }
  .sol-difficulty > span { padding: 0 8px 0 9px; color: #a89b84; font-family: var(--font-label); font-size: 9px; font-weight: 500; letter-spacing: 0.1em; text-transform: uppercase; line-height: 1; white-space: nowrap; }
  .suit-btn { display: inline-flex; align-items: center; justify-content: center; min-height: 29px; padding: 0 11px; border: 0; border-radius: 999px; background: transparent; color: var(--cream-soft); font-family: var(--font-label); font-size: 10px; font-weight: 500; letter-spacing: 0.025em; white-space: nowrap; cursor: pointer; transition: background 0.15s ease, color 0.15s ease; }
  .suit-btn:hover { background: rgba(255, 244, 222, 0.08); color: #fff1d8; }
  .suit-btn.selected { background: linear-gradient(180deg, #f4b661 0%, #dd9941 100%); color: #1c1309; font-weight: 700; box-shadow: 0 2px 10px rgba(231, 150, 58, 0.24), inset 0 1px 0 rgba(255, 255, 255, 0.28); }
  .sol-counts { margin-left: auto; display: flex; align-items: center; gap: 6px; }
  .sol-counts > span { display: inline-flex; align-items: center; gap: 4px; padding: 7px 10px; border: 1px solid rgba(244, 223, 189, 0.085); border-radius: 9px; background: rgba(7, 11, 8, 0.34); color: #a99e8c; font-family: var(--font-label); font-size: 9px; font-weight: 500; letter-spacing: 0.06em; line-height: 1; text-transform: uppercase; white-space: nowrap; }
  .sol-counts b { color: #f2d6a6; font-family: var(--font-label); font-size: 12px; font-weight: 600; letter-spacing: 0.02em; }

  .sol-play { position: relative; flex: 1 1 auto; min-height: 0; margin: 0 calc(14px + var(--safe-right)) 0 calc(14px + var(--safe-left)); border: 1px solid rgba(244, 223, 189, 0.17); border-radius: 22px; overflow: hidden; background: #171914; box-shadow: 0 24px 58px rgba(0, 0, 0, 0.42), inset 0 1px 0 rgba(255, 255, 255, 0.07); }
  .sol-table-photo { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; pointer-events: none; user-select: none; filter: saturate(0.9) brightness(0.72); transform: scale(1.02); }
  .sol-table-veil { position: absolute; inset: 0; pointer-events: none; background: radial-gradient(ellipse at 50% 34%, rgba(6, 10, 7, 0.10) 0%, rgba(6, 10, 7, 0.30) 55%, rgba(4, 7, 5, 0.68) 100%), linear-gradient(180deg, rgba(4, 7, 5, 0.42) 0%, transparent 16%, transparent 78%, rgba(4, 7, 5, 0.52) 100%); }
  .sol-play-scroll { position: relative; z-index: 2; height: 100%; overflow-y: auto; overflow-x: hidden; padding: 12px clamp(8px, 1.5vw, 22px) 12px; scrollbar-width: thin; scrollbar-color: rgba(235, 207, 152, 0.42) transparent; }
  .sol-play-scroll::-webkit-scrollbar { width: 8px; }
  .sol-play-scroll::-webkit-scrollbar-thumb { background: rgba(235, 207, 152, 0.3); border-radius: 999px; }

  .sol-toprow { display: flex; align-items: flex-start; justify-content: space-between; gap: 14px; margin-bottom: 13px; }
  .sol-stock-area { display: flex; flex-direction: column; align-items: center; gap: 4px; flex: 0 0 auto; }
  .sol-stock-btn { position: relative; width: var(--sol-cw); height: var(--sol-card-h); flex: 0 0 auto; cursor: pointer; border-radius: calc(var(--sol-cw) * 0.085); }
  .sol-stock-btn.dim { opacity: 0.72; }
  .sol-stock-btn .stock-layer { position: absolute; display: block; width: var(--sol-cw); height: var(--sol-card-h); border-radius: inherit; pointer-events: none; }
  .sol-stock-btn .stock-layer :global(.playing-card) { width: var(--sol-cw); height: var(--sol-card-h); animation: none; }
  .sol-stock-btn .stock-layer.under { left: 4px; top: -4px; opacity: 0.7; filter: brightness(0.82); }
  .sol-stock-btn .stock-layer.top { left: 0; top: 0; filter: drop-shadow(0 5px 7px rgba(0, 0, 0, 0.42)); }
  .sol-stock-btn:hover .stock-layer.top { filter: drop-shadow(0 5px 9px rgba(0, 0, 0, 0.5)) brightness(1.06); }
  .sol-stock-btn:active .stock-layer.top { transform: translateY(2px); }
  .stock-badge { position: absolute; z-index: 2; right: -5px; bottom: -5px; display: grid; place-items: center; min-width: 23px; height: 23px; padding: 0 5px; border: 2px solid #141910; border-radius: 99px; background: linear-gradient(180deg, #f3bd6b, #df9c47); color: #22170b; font-family: var(--font-label); font-size: 12px; font-weight: 700; line-height: 1; box-shadow: 0 3px 8px rgba(0, 0, 0, 0.42); }
  .stock-empty-slot { display: block; width: var(--sol-cw); height: var(--sol-card-h); border: 2px dashed rgba(239, 217, 175, 0.3); border-radius: calc(var(--sol-cw) * 0.085); background: rgba(4, 12, 8, 0.18); }
  .sol-stock-label { color: #d9ccb4; font-family: var(--font-label); font-size: 8.5px; font-weight: 500; letter-spacing: 0.07em; text-transform: uppercase; text-align: center; line-height: 1.25; text-shadow: 0 1px 6px rgba(0, 0, 0, 0.8); }

  .sol-foundations { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: clamp(3px, 0.5vw, 7px); padding-top: 2px; max-width: 72%; }
  .sol-found { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 1px; width: calc(var(--sol-w) * var(--ck) * 0.74); height: calc(var(--sol-w) * var(--ck) * 0.98); border: 1px solid rgba(242, 222, 184, 0.22); border-radius: 5px; background: rgba(7, 11, 8, 0.32); box-shadow: inset 0 0 10px rgba(0, 0, 0, 0.2); color: #e8d8bc; backdrop-filter: blur(3px); }
  .sol-found.filled { border-color: rgba(255, 231, 190, 0.6); background: linear-gradient(165deg, #faf0dc, #e5d2af); box-shadow: 0 3px 7px rgba(0, 0, 0, 0.35), inset 0 1px 0 rgba(255, 255, 255, 0.6); }
  .sol-found b { font-family: Georgia, 'Times New Roman', serif; font-size: calc(var(--sol-w) * var(--ck) * 0.42); font-weight: 400; line-height: 0.9; color: #15261c; }
  .sol-found.red b { color: #a7332a; }
  .sol-found small { font-family: var(--font-label); font-size: calc(var(--sol-w) * var(--ck) * 0.115); font-weight: 700; letter-spacing: 0.02em; line-height: 1; color: #605847; }

  .sol-board-scroll { width: 100%; overflow-x: auto; overflow-y: visible; padding-bottom: 2px; scrollbar-width: thin; scrollbar-color: rgba(235, 207, 152, 0.4) transparent; }
  .sol-board { display: flex; align-items: flex-start; justify-content: center; gap: var(--sol-gap); width: max-content; min-width: 100%; margin: 0 auto; padding-top: 2px; }
  .sol-column { position: relative; flex: 0 0 auto; width: var(--sol-cw); min-height: var(--sol-card-h); border-radius: calc(var(--sol-cw) * 0.085); }
  .sol-column.can-drop::after { content: ''; position: absolute; inset: -4px; border: 2px dashed rgba(255, 214, 148, 0.68); border-radius: calc(var(--sol-cw) * 0.11); pointer-events: none; box-shadow: 0 0 20px rgba(255, 199, 120, 0.15); }
  .sol-card { position: absolute; left: 0; width: var(--sol-cw); border-radius: calc(var(--sol-cw) * 0.085); }
  .sol-card :global(.playing-card) { width: var(--sol-cw); height: var(--sol-card-h); box-shadow: 0 3px 7px rgba(0, 0, 0, 0.36); }
  .sol-card.picked :global(.playing-card) { box-shadow: 0 0 0 2px #ffd391, 0 0 0 5px rgba(255, 195, 105, 0.24), 0 10px 22px rgba(0, 0, 0, 0.46); }
  .sol-card.picked { z-index: 8; }
  .sol-empty-slot { display: block; width: var(--sol-cw); height: var(--sol-card-h); padding: 0; border: 2px dashed rgba(239, 217, 175, 0.3); border-radius: calc(var(--sol-cw) * 0.085); background: rgba(4, 12, 8, 0.14); cursor: pointer; }
  .sol-empty-slot:hover { border-color: rgba(255, 220, 166, 0.55); }

  .sol-foot { flex: 0 0 auto; display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 7px calc(20px + var(--safe-right)) calc(9px + var(--safe-bottom)) calc(20px + var(--safe-left)); }
  .sol-hint { display: flex; align-items: flex-start; gap: 6px; max-width: 900px; color: #b9ae9b; font-size: 11px; line-height: 1.4; text-shadow: 0 1px 7px rgba(0, 0, 0, 0.75); }
  .sol-hint :global(svg) { flex: 0 0 auto; margin-top: 1px; color: var(--amber); opacity: 0.9; }
  .sol-choice-count { flex: 0 0 auto; color: #efca94; font-family: var(--font-label); font-size: 9px; font-weight: 500; letter-spacing: 0.06em; text-transform: uppercase; }

  .sol-win-overlay { z-index: 80; }
  .sol-help-overlay { z-index: 85; align-items: center; }
  .sol-win-card, .sol-help-card { width: min(470px, 100%); }
  .sol-win-card { text-align: center; }
  .sol-win-seal { display: grid; place-items: center; width: 66px; height: 66px; margin: 0 auto 14px; border: 1px solid rgba(245, 212, 159, 0.52); border-radius: 50%; background: radial-gradient(circle at 36% 28%, #9f7745, #3b2918 72%); color: #ffe2b0; font-family: Georgia, 'Times New Roman', serif; font-size: 36px; line-height: 1; box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.14), 0 8px 22px rgba(0, 0, 0, 0.4); }
  .sol-win-card h2 { margin-top: 5px; font-family: var(--font-display); font-size: clamp(28px, 4vw, 36px); font-weight: 400; line-height: 1.08; color: #f8ead5; }
  .sol-win-card p { max-width: 330px; margin: 9px auto 0; color: #b3a895; font-size: 12.5px; line-height: 1.55; }
  .sol-win-actions { display: flex; justify-content: center; flex-wrap: wrap; gap: 8px; margin-top: 19px; }
  .sol-win-actions .btn { min-height: 44px; font-size: 11px; padding: 0 17px; }
  .sol-help-card { text-align: left; max-height: 100%; overflow-y: auto; }
  .sol-help-card .modal-head { margin-bottom: 10px; }
  .sol-help-intro { color: #d4c6ae; font-size: 13px; line-height: 1.55; }
  .sol-help-list { display: flex; flex-direction: column; gap: 9px; margin-top: 14px; }
  .sol-help-list > div { padding: 9px 11px; border: 1px solid rgba(244, 223, 189, 0.1); border-radius: 9px; background: rgba(5, 9, 7, 0.28); }
  .sol-help-list b { color: #f1cf96; font-family: var(--font-label); font-size: 11px; font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; }
  .sol-help-list p { margin-top: 3px; color: #ada28f; font-size: 11.5px; line-height: 1.5; }
  .sol-help-tip { margin-top: 12px; color: #928a7b; font-size: 10.5px; line-height: 1.5; }
  .sol-help-actions { display: flex; justify-content: flex-end; margin-top: 15px; }

  @media (max-width: 720px) {
    .sol-screen { --sol-w: clamp(32px, 8.1vw, 44px); --sol-gap: clamp(2px, 0.55vw, 4px); --sol-up-step: calc(var(--sol-card-h) * 0.29); --sol-down-step: calc(var(--sol-card-h) * 0.15); }
    .sol-header { gap: 8px; padding: calc(8px + var(--safe-top)) calc(10px + var(--safe-right)) 5px calc(10px + var(--safe-left)); }
    .sol-brand { display: none; }
    .sol-heading { margin-left: 0; border-left: 0; padding-left: 1px; gap: 1px; }
    .sol-heading span { font-size: 7.5px; letter-spacing: 0.12em; }
    .sol-heading h1 { font-size: 24px; }
    .sol-head-actions { gap: 4px; }
    .sol-icon-btn { width: 33px; height: 33px; min-width: 33px; padding: 0; }
    .sol-back-btn { width: auto; padding: 0 9px; }
    .sol-back-btn span { display: none; }
    .sol-toolbar { margin: 0 calc(9px + var(--safe-right)) 7px calc(9px + var(--safe-left)); gap: 5px 7px; }
    .sol-tool-group { gap: 4px; }
    .sol-tool-group .btn { min-height: 32px; padding: 0 10px; font-size: 9.5px; border-radius: 9px; gap: 4px; }
    .sol-difficulty { padding: 2px; }
    .sol-difficulty > span { display: none; }
    .suit-btn { min-height: 28px; padding: 0 9px; font-size: 9px; }
    .sol-counts { margin-left: auto; gap: 4px; }
    .sol-counts > span { padding: 6px 7px; font-size: 8px; letter-spacing: 0.035em; gap: 3px; }
    .sol-counts b { font-size: 10.5px; }
    .sol-play { margin: 0 calc(5px + var(--safe-right)) 0 calc(5px + var(--safe-left)); border-radius: 14px; }
    .sol-play-scroll { padding: 8px 5px 8px; }
    .sol-toprow { gap: 8px; margin-bottom: 8px; align-items: flex-start; }
    .sol-foundations { gap: 3px; max-width: 76%; padding-top: 1px; }
    .sol-found { border-radius: 3px; }
    .sol-stock-label { font-size: 7px; letter-spacing: 0.035em; }
    .stock-badge { min-width: 18px; height: 18px; font-size: 10px; border-width: 1.5px; right: -4px; bottom: -4px; }
    .sol-stock-btn .stock-layer.under { left: 3px; top: -3px; }
    .sol-foot { padding: 5px calc(10px + var(--safe-right)) calc(6px + var(--safe-bottom)) calc(10px + var(--safe-left)); }
    .sol-hint { font-size: 9.5px; line-height: 1.35; gap: 4px; }
    .sol-hint :global(svg) { width: 12px; height: 12px; }
    .sol-choice-count { display: none; }
    .sol-win-card { padding: 22px 17px 18px; }
    .sol-help-card { padding: 19px 15px 17px; }
    .sol-help-list p { font-size: 11px; }
  }
  @media (max-height: 650px) and (min-width: 721px) {
    .sol-header { padding-top: calc(7px + var(--safe-top)); }
    .sol-toolbar { margin-bottom: 5px; }
    .sol-tool-group .btn { min-height: 31px; }
    .suit-btn { min-height: 26px; }
    .sol-play-scroll { padding-top: 8px; padding-bottom: 7px; }
    .sol-toprow { margin-bottom: 8px; }
    .sol-foot { padding-top: 4px; padding-bottom: 5px; }
  }
</style>
