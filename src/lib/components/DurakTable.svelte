<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import GameTopBar from './GameTopBar.svelte';
  import Icon from './Icon.svelte';
  import PlayingCard from './PlayingCard.svelte';
  import { app } from '../state.svelte';
  import { TABLE_IMAGES } from '../tables';
  import {
    avatarGradient,
    beats,
    cardCountLabel,
    cardLabel,
    displayPlayerName,
    initials,
    isRedSuit,
    plural,
    sortDurakHand,
    suitSymbol,
    tableAllBeaten,
  } from '../format';
  import type { BanterLine, Card, GameSnapshot, PlayerPublic } from '../types';
  import { playSound } from '../sound';
  import { ACHIEVEMENT_BY_ID } from '../achievements';

  const ru = {
    joker: 'Джокер', trumpCard: 'козырь', yourCard: 'твоя карта',
    cards: (n: number) => `${n} ${plural(n, ['карта', 'карты', 'карт'])}`,
    bito: 'Бито', take: 'Забрать', cover: 'Крыть', transfer: 'Перевести',
    hintAttackEmpty: 'Кликни карту или тащи её на стол — сразу в атаку.',
    hintAttackTable: 'Кликни карту — она сразу ляжет на стол. Или тащи вверх.',
    hintToss: 'Подкинь ещё карту того же достоинства — или жми «Бито».',
    hintOnlyBito: 'Добавлять нечего — жми «Бито».',
    hintLimit: 'Лимит коня исчерпан — больше не подкинуть. Жми «Бито».',
    hintDefend: 'Тащи карту на атаку или кликни по ней, чтобы выбрать.',
    hintCover: 'Кликни по атаке, которую кроешь. Или тащи карту на неё.',
    hintTransfer: 'Кликни по атаке, чтобы перевести ход, или тащи карту на стол.',
    hintBad: 'Эта карта сейчас не подходит.',
    hintSelectTarget: 'Выбери атаку на столе или перетащи карту на неё.',
    waitTurn: (name: string) => `${name} ходит…`,
    deckEmpty: 'Колода вышла', deck: 'Колода', trumpLabel: 'Козырь',
    emptyHand: 'Карт нет — рука пуста.',
    opponentAria: (name: string, count: number, active: boolean) => `${name}, ${count} ${plural(count, ['карта', 'карты', 'карт'])}, ${active ? 'ходит' : 'ждёт'}`,
    handAria: (label: string) => label,
    resultKicker: 'Партия окончена', foolTitle: 'Ну ты и дурак…', winTitle: 'Ты в дамках!', neutralTitle: 'Партия окончена',
    foolText: 'В этот раз карты остались у тебя. Ничего — следующий кон при твоих.',
    winText: (fool: string) => `Ты вышел из игры. ${fool} остался в дураках.`,
    neutralText: (fool: string) => `Дурак — ${fool}.`,
    rematch: 'Реванш', toMenu: 'В меню',
    hintHost: 'Гости останутся за столом — раздача начнётся сразу.',
    hintOffline: 'Те же соперники, та же компания. Погнали ещё.',
    waitRematch: (host: string) => `Ждём, пока ${host} начнёт реванш…`,
    leaveSettingsHint: 'Настройки — в меню сверху справа.',
    pagonFoolTitle: 'Дурак с пагоном…',
    pagonWinTitle: 'Победа с пагоном!',
    pagonFoolText: (names: string) => `Тебе пагон: ${names} вышли на шестёрке. Такое не отмывается.`,
    pagonWinText: (fool: string) => `Ты вышел на шестёрке и повесил пагон. ${fool} остался в дураках — это надолго.`,
    pagonNeutralText: (names: string, fool: string) => `Пагон повешен: ${names} вышли на шестёрке. ${fool} остался в дураках.`,
    pagonBadgeTitle: 'Пагон: последняя карта — шестёрка',
    pagonStamp: 'ПАГОН', pagonStampSub: 'последняя карта — 6',
    rewardWin: 'Награда за победу', rewardNone: 'В этот раз без награды', unlockedLabel: 'Новая ачивка', pagonBonus: 'включая бонус за пагон',
  };
  const en = {
    joker: 'Joker', trumpCard: 'trump', yourCard: 'your card',
    cards: (n: number) => `${n} card${n === 1 ? '' : 's'}`,
    bito: 'Done', take: 'Take', cover: 'Cover', transfer: 'Pass on',
    hintAttackEmpty: 'Click a card or drag it up to the table — it attacks at once.',
    hintAttackTable: 'Click a card and it lands on the table. Or drag it up.',
    hintToss: 'Toss another card of the same rank — or hit “Done”.',
    hintOnlyBito: 'Nothing to add — hit “Done”.',
    hintLimit: 'Bout limit reached — nothing more to toss. Hit “Done”.',
    hintDefend: 'Drag a card onto an attack, or click a card to select it.',
    hintCover: 'Click the attack you want to cover. Or drag your card onto it.',
    hintTransfer: 'Click an attack to pass the turn on, or drag your card onto it.',
    hintBad: 'That card does not fit right now.',
    hintSelectTarget: 'Pick an attack on the table, or drag your card onto it.',
    waitTurn: (name: string) => `${name} is thinking…`,
    deckEmpty: 'Deck is empty', deck: 'Deck', trumpLabel: 'Trump',
    emptyHand: 'No cards — your hand is empty.',
    opponentAria: (name: string, count: number, active: boolean) => `${name}, ${count} card${count === 1 ? '' : 's'}, ${active ? 'active' : 'waiting'}`,
    handAria: (label: string) => label,
    resultKicker: 'Game over', foolTitle: 'Well, you’re the fool…', winTitle: 'You’re in the clear!', neutralTitle: 'Game over',
    foolText: 'You were left holding the cards this time. No worries — the next round is yours.',
    winText: (fool: string) => `You are out. ${fool} is left as the fool.`,
    neutralText: (fool: string) => `${fool} is the fool.`,
    rematch: 'Rematch', toMenu: 'Main menu',
    hintHost: 'Guests stay at the table — the next deal starts right away.',
    hintOffline: 'Same rivals, same crew. Let’s go again.',
    waitRematch: (host: string) => `Waiting for ${host} to start a rematch…`,
    leaveSettingsHint: 'Settings are in the top-right menu.',
    pagonFoolTitle: 'The fool, with a pagon…',
    pagonWinTitle: 'A win with a pagon!',
    pagonFoolText: (names: string) => `You’ve been pagon’d: ${names} went out on a six. That doesn’t wash off.`,
    pagonWinText: (fool: string) => `You went out on a six and hung a pagon. ${fool} is left as the fool — that’ll stick.`,
    pagonNeutralText: (names: string, fool: string) => `Pagon hung: ${names} went out on a six. ${fool} is left as the fool.`,
    pagonBadgeTitle: 'Pagon: last card was a six',
    pagonStamp: 'PAGON', pagonStampSub: 'last card — 6',
    rewardWin: 'Win reward', rewardNone: 'No reward this time', unlockedLabel: 'New achievement', pagonBonus: 'includes pagon bonus',
  };
  const S = $derived(app.language === 'ru' ? ru : en);

  const snap = $derived(app.snapshot as GameSnapshot);
  const meId = $derived(app.selfId);
  const players = $derived(snap.players);
  const opponents = $derived(players.filter((p) => p.id !== meId));
  const defender = $derived(players.find((p) => p.id === snap.defenderId) ?? null);
  const turnPlayer = $derived(players.find((p) => p.id === snap.turnId) ?? null);
  const isPlaying = $derived(snap.phase === 'playing');
  const isMyTurn = $derived(isPlaying && snap.turnId === meId);
  const amDefender = $derived(isPlaying && snap.defenderId === meId);
  const tableEmpty = $derived(snap.tablePairs.length === 0);
  const allBeaten = $derived(tableAllBeaten(snap));
  const sortedHand = $derived(sortDurakHand(snap.myHand, snap.trump));
  const isFool = $derived(snap.phase === 'finished' && snap.loserId === meId);
  const iWon = $derived(snap.phase === 'finished' && snap.winnerIds.includes(meId) && !isFool);
  const fool = $derived(players.find((p) => p.id === snap.loserId) ?? null);
  const pagonBy = $derived(snap.pagonBy ?? []);
  const hostPlayer = $derived(players.find((p) => p.id === 'host') ?? null);
  const offline = $derived(app.kind === 'lan_client' && app.connection !== 'online');
  const tableBg = $derived(TABLE_IMAGES[app.activeTableTheme]);

  // ——— Local interaction state ——————————————————————————————————
  let selectedCardId = $state<string | null>(null);
  let suggestedRank = $state<number | null>(null);
  let shake = $state<{ id: string; nonce: number } | null>(null);
  let shakeRaf = 0;
  let shakeTimer: ReturnType<typeof setTimeout> | null = null;
  let shakeSeq = 0;
  let suppressClickId: string | null = null;
  let drag = $state<{
    cardId: string; startX: number; startY: number; x: number; y: number;
    moved: boolean; overPair: number | null; overTable: boolean;
  } | null>(null);
  let banterLine = $state<BanterLine | null>(null);
  let lastBanterSeen = 0;
  let banterTimer: ReturnType<typeof setTimeout> | null = null;
  let handEl: HTMLDivElement | undefined = $state();
  let handTick = $state(0);
  let handOverlap = $state(0);
  let handObserver: ResizeObserver | null = null;

  // TZ 1.0A: at a large cardScale the fan may get wider than the screen.
  // Increase card overlap instead of shrinking cards, keeping every card tappable.
  $effect(() => {
    const el = handEl;
    const count = sortedHand.length;
    app.cardScale;
    app.uiScale;
    handTick;
    if (!el) {
      handOverlap = 0;
      return;
    }
    if (count <= 1) {
      handOverlap = 0;
      return;
    }
    const scale = app.uiScale / 100;
    const slots = el.querySelectorAll('.hand-slot');
    const inner = el.querySelector('.hand-inner');
    if (!slots.length || !inner) return;
    const style = getComputedStyle(el);
    const innerStyle = getComputedStyle(inner);
    const padding = (parseFloat(style.paddingLeft) + parseFloat(style.paddingRight)) * scale;
    const gap = parseFloat(innerStyle.columnGap || '0') * scale;
    const available = el.clientWidth * scale - padding;
    const cardWidth = slots[0].getBoundingClientRect().width;
    if (cardWidth <= 0) return;
    const needed = count * cardWidth + (count - 1) * gap - available;
    const overlapVisual = needed > 0 ? Math.min(needed / (count - 1), cardWidth * 0.62) : 0;
    handOverlap = overlapVisual / scale;
  });

  onMount(() => {
    if (typeof ResizeObserver !== 'undefined' && handEl) {
      handObserver = new ResizeObserver(() => { handTick += 1; });
      handObserver.observe(handEl);
    }
    const bump = () => { handTick += 1; };
    window.addEventListener('resize', bump);
    return () => window.removeEventListener('resize', bump);
  });

  const tableRanks = $derived.by(() => {
    const ranks = new Set<number>();
    for (const pair of snap.tablePairs) {
      ranks.add(pair.attack.rank);
      if (pair.defense) ranks.add(pair.defense.rank);
    }
    return ranks;
  });
  // The limit is calculated by the Rust engine from the defender's hand at
  // the start of the bout (and the six-attack cap), not their shrinking hand.
  const slotsLeft = $derived(snap.maxAttackSlots ?? 0);

  const legalAttackIds = $derived.by(() => {
    const ids = new Set<string>();
    if (!isMyTurn || amDefender || snap.phase !== 'playing') return ids;
    if (tableEmpty) {
      for (const card of snap.myHand) ids.add(card.id);
      return ids;
    }
    if (!allBeaten || slotsLeft <= 0) return ids;
    for (const card of snap.myHand) if (tableRanks.has(card.rank)) ids.add(card.id);
    return ids;
  });

  function nextActiveAfter(fromId: string): PlayerPublic | null {
    const count = players.length;
    const start = players.findIndex((p) => p.id === fromId);
    if (start < 0) return null;
    for (let step = 1; step < count; step++) {
      const p = players[(start + step) % count];
      if (p.id === meId) continue;
      if (snap.winnerIds.includes(p.id)) continue;
      return p;
    }
    return null;
  }
  const nextDefender = $derived(amDefender ? nextActiveAfter(meId) : null);
  const transferBase = $derived(
    isMyTurn && amDefender && !tableEmpty &&
    snap.tablePairs.every((p) => p.defense === null) &&
    !!snap.config.durakRules?.transferable,
  );
  function canTransferCard(card: Card): boolean {
    return (
      transferBase &&
      !!nextDefender &&
      nextDefender.id !== meId &&
      card.rank === snap.tablePairs[0]?.attack.rank &&
      nextDefender.cardCount >= snap.tablePairs.length + 1
    );
  }

  const selectedCard = $derived(sortedHand.find((c) => selectedCardId === c.id) ?? null);
  const markedTargets = $derived.by(() => {
    const map = new Map<number, 'defend' | 'transfer'>();
    if (!selectedCard || !isMyTurn || !amDefender || snap.phase !== 'playing') return map;
    snap.tablePairs.forEach((pair, index) => {
      if (pair.defense) return;
      if (canTransferCard(selectedCard)) map.set(index, 'transfer');
      else if (beats(pair.attack, selectedCard, snap.trump)) map.set(index, 'defend');
    });
    return map;
  });
  const suggestedIds = $derived.by(() => {
    const ids = new Set<string>();
    if (!isMyTurn || amDefender || tableEmpty || !allBeaten || slotsLeft <= 0) return ids;
    if (suggestedRank !== null && tableRanks.has(suggestedRank)) {
      for (const card of snap.myHand) if (card.rank === suggestedRank) ids.add(card.id);
      if (ids.size > 0) return ids;
    }
    // If our own first-throw rank is gone, softly glow every card that is
    // still legal to toss, so the player never has to guess.
    for (const id of legalAttackIds) ids.add(id);
    return ids;
  });

  const showBito = $derived(isMyTurn && !amDefender && !tableEmpty && allBeaten);
  const showTake = $derived(isMyTurn && amDefender && !tableEmpty);

  const hint = $derived.by(() => {
    if (snap.phase === 'finished') return '';
    if (!isPlaying) return '';
    if (!isMyTurn) return turnPlayer ? S.waitTurn(shownName(turnPlayer.name)) : '';
    if (amDefender) {
      if (selectedCard) {
        if (canTransferCard(selectedCard)) return S.hintTransfer;
        if (markedTargets.size > 0) return S.hintCover;
        return S.hintBad;
      }
      const autoIds = snap.tablePairs.filter((p) => !p.defense).length;
      const coverable = sortedHand.some((c) => snap.tablePairs.some((p) => !p.defense && beats(p.attack, c, snap.trump)));
      if (autoIds === 1 && coverable) return S.hintDefend;
      return S.hintDefend;
    }
    if (tableEmpty) return S.hintAttackEmpty;
    if (legalAttackIds.size > 0) return S.hintToss;
    if (slotsLeft <= 0) return S.hintLimit;
    return S.hintOnlyBito;
  });

  $effect(() => {
    if (selectedCardId && (!isMyTurn || !amDefender || !snap.myHand.some((c) => c.id === selectedCardId))) {
      selectedCardId = null;
    }
  });
  $effect(() => {
    if (suggestedRank !== null && (tableEmpty || !tableRanks.has(suggestedRank))) {
      suggestedRank = null;
    }
  });
  $effect(() => {
    if (!snap.banter) return;
    if (!app.botBanterEnabled) {
      banterLine = null;
      return;
    }
    if (snap.banter.id === lastBanterSeen) return;
    lastBanterSeen = snap.banter.id;
    banterLine = snap.banter;
    if (banterTimer) clearTimeout(banterTimer);
    const shownId = snap.banter.id;
    banterTimer = setTimeout(() => {
      if (banterLine?.id === shownId) banterLine = null;
    }, 5200);
  });
  $effect(() => {
    if (!app.botBanterEnabled) banterLine = null;
  });
  onDestroy(() => {
    if (banterTimer) clearTimeout(banterTimer);
    if (shakeTimer) clearTimeout(shakeTimer);
    cancelAnimationFrame(shakeRaf);
    handObserver?.disconnect();
    drag = null;
  });

  function cardName(card: Card): string {
    return card.joker ? S.joker : cardLabel(card);
  }
  function handCardLabel(card: Card): string {
    if (card.joker) return S.joker;
    return `${cardLabel(card)}, ${card.suit === snap.trump ? S.trumpCard : S.yourCard}`;
  }
  function invalidCard(cardId: string) {
    cancelAnimationFrame(shakeRaf);
    if (shakeTimer) clearTimeout(shakeTimer);
    shake = null;
    shakeRaf = requestAnimationFrame(() => {
      shake = { id: cardId, nonce: ++shakeSeq };
      shakeTimer = setTimeout(() => {
        if (shake?.nonce === shakeSeq) shake = null;
      }, 340);
    });
    try {
      navigator.vibrate?.(12);
    } catch {
      // vibration is optional
    }
  }

  function canAct() {
    return snap.phase === 'playing' && isMyTurn && !app.busy && !offline;
  }

  function sendAttack(card: Card) {
    if (!canAct() || amDefender) {
      invalidCard(card.id);
      return false;
    }
    if (!legalAttackIds.has(card.id)) {
      invalidCard(card.id);
      return false;
    }
    suggestedRank = card.rank;
    selectedCardId = null;
    playSound('deal');
    void app.send({ type: 'durak_attack', cardIds: [card.id] });
    return true;
  }

  function sendDefend(pairIndex: number, card: Card) {
    if (!canAct() || !amDefender) return false;
    const pair = snap.tablePairs[pairIndex];
    if (!pair || pair.defense || !beats(pair.attack, card, snap.trump)) {
      invalidCard(card.id);
      return false;
    }
    selectedCardId = null;
    playSound('deal');
    void app.send({ type: 'durak_defend', pairIndex, cardId: card.id });
    return true;
  }

  function sendTransfer(card: Card) {
    if (!canAct() || !amDefender || !canTransferCard(card)) {
      invalidCard(card.id);
      return false;
    }
    selectedCardId = null;
    playSound('deal');
    void app.send({ type: 'durak_transfer', cardId: card.id });
    return true;
  }

  function targetAction(cardId: string, pairIndex: number): 'defend' | 'transfer' | null {
    if (!isMyTurn || !amDefender || snap.phase !== 'playing') return null;
    const pair = snap.tablePairs[pairIndex];
    if (!pair || pair.defense) return null;
    const card = snap.myHand.find((c) => c.id === cardId);
    if (!card) return null;
    if (canTransferCard(card)) return 'transfer';
    if (beats(pair.attack, card, snap.trump)) return 'defend';
    return null;
  }

  function activateTarget(index: number) {
    if (!selectedCard) return;
    const action = markedTargets.get(index);
    if (action === 'transfer') sendTransfer(selectedCard);
    else if (action === 'defend') sendDefend(index, selectedCard);
  }

  function handleCardClick(card: Card) {
    if (suppressClickId === card.id) {
      suppressClickId = null;
      return;
    }
    if (app.busy || offline || snap.phase !== 'playing') return;
    if (!isMyTurn) {
      invalidCard(card.id);
      return;
    }
    if (!amDefender) {
      sendAttack(card);
      return;
    }
    // Defender: one-click smart auto-cover, otherwise click-to-select.
    if (selectedCardId) {
      if (selectedCardId === card.id) {
        selectedCardId = null;
        playSound('select');
        return;
      }
      const useful = canTransferCard(card) ||
        snap.tablePairs.some((pair) => !pair.defense && beats(pair.attack, card, snap.trump));
      if (useful) {
        selectedCardId = card.id;
        playSound('select');
      } else invalidCard(card.id);
      return;
    }
    if (canTransferCard(card)) {
      selectedCardId = card.id;
      playSound('select');
      return;
    }
    const validPairs: number[] = [];
    snap.tablePairs.forEach((pair, index) => {
      if (!pair.defense && beats(pair.attack, card, snap.trump)) validPairs.push(index);
    });
    if (validPairs.length === 1) {
      sendDefend(validPairs[0], card);
    } else if (validPairs.length > 1) {
      selectedCardId = card.id;
      playSound('select');
    } else {
      invalidCard(card.id);
    }
  }

  function beginDrag(event: PointerEvent, card: Card) {
    if (event.pointerType === 'mouse' && event.button !== 0) return;
    if (snap.phase !== 'playing' || app.busy || offline) return;
    drag = {
      cardId: card.id, startX: event.clientX, startY: event.clientY,
      x: event.clientX, y: event.clientY, moved: false, overPair: null, overTable: false,
    };
  }

  function pairAt(x: number, y: number): number | null {
    const el = document.elementFromPoint(x, y);
    const pair = el?.closest('[data-pair-index]');
    if (!pair) return null;
    const value = Number(pair.getAttribute('data-pair-index'));
    return Number.isFinite(value) ? value : null;
  }
  function tableAt(x: number, y: number): boolean {
    const el = document.elementFromPoint(x, y);
    return !!el?.closest('[data-table-drop]');
  }

  function onWindowPointerMove(event: PointerEvent) {
    if (!drag) return;
    const moved = drag.moved || Math.hypot(event.clientX - drag.startX, event.clientY - drag.startY) > 7;
    if (!moved) {
      drag = { ...drag, x: event.clientX, y: event.clientY };
      return;
    }
    if (!drag.moved) {
      selectedCardId = null;
    }
    let overPair: number | null = null;
    let overTable = false;
    if (amDefender) {
      const index = pairAt(event.clientX, event.clientY);
      if (index !== null && targetAction(drag.cardId, index)) overPair = index;
    } else {
      overTable = tableAt(event.clientX, event.clientY);
    }
    drag = { ...drag, x: event.clientX, y: event.clientY, moved: true, overPair, overTable };
  }

  function onWindowPointerUp(event: PointerEvent) {
    if (!drag) return;
    const finished = drag;
    drag = null;
    if (!finished.moved) return; // a normal click follows
    const draggedId = finished.cardId;
    suppressClickId = draggedId;
    setTimeout(() => {
      if (suppressClickId === draggedId) suppressClickId = null;
    }, 350);
    if (app.busy || offline || snap.phase !== 'playing' || !isMyTurn) {
      invalidCard(draggedId);
      return;
    }
    const card = snap.myHand.find((c) => c.id === draggedId);
    if (!card) {
      invalidCard(draggedId);
      return;
    }
    if (amDefender) {
      const index = pairAt(event.clientX, event.clientY);
      const action = index !== null ? targetAction(draggedId, index) : null;
      if (action === 'transfer') sendTransfer(card);
      else if (action === 'defend' && index !== null) sendDefend(index, card);
      else invalidCard(draggedId);
    } else if (tableAt(event.clientX, event.clientY) || finished.overTable) {
      sendAttack(card);
    } else {
      invalidCard(draggedId);
    }
  }

  function onWindowPointerCancel() {
    if (drag) drag = null;
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      selectedCardId = null;
      drag = null;
    }
  }

  async function passBout() {
    if (!showBito || app.busy || offline) return;
    selectedCardId = null;
    playSound('click');
    await app.send({ type: 'durak_pass' });
  }
  async function takeCards() {
    if (!showTake || app.busy || offline) return;
    selectedCardId = null;
    playSound('deal');
    await app.send({ type: 'durak_take' });
  }
  async function rematch() {
    playSound('click');
    await app.rematch();
  }
  async function leaveToMenu() {
    await app.leaveSession();
  }
  function banterText(line: BanterLine): string {
    return app.language === 'ru' ? line.textRu : line.textEn;
  }
  function shownName(name: string) {
    return displayPlayerName(name, app.language);
  }
  function seatIsActive(player: PlayerPublic) {
    return isPlaying && player.id === snap.turnId;
  }
  function coinLabel(value: number) {
    return new Intl.NumberFormat(app.language === 'ru' ? 'ru-RU' : 'en-US').format(value);
  }
  function achievementName(id: string) {
    return ACHIEVEMENT_BY_ID[id]?.name[app.language] ?? id;
  }
  function playerNameById(id: string) {
    const player = players.find((p) => p.id === id);
    return player ? shownName(player.name) : (app.language === 'ru' ? 'Игрок' : 'Player');
  }
  const pagonWinMe = $derived(iWon && pagonBy.includes(meId));
  const pagonAgainstMe = $derived(isFool && pagonBy.length > 0);
  const pagonNames = $derived(pagonBy.map(playerNameById).join(app.language === 'ru' ? ' и ' : ' and '));
  const resultTitle = $derived(
    pagonAgainstMe ? S.pagonFoolTitle
      : pagonWinMe ? S.pagonWinTitle
        : isFool ? S.foolTitle
          : iWon ? S.winTitle
            : S.neutralTitle,
  );
  const resultText = $derived.by(() => {
    const foolName = fool ? shownName(fool.name) : (app.language === 'ru' ? 'Соперник' : 'Your rival');
    if (isFool) return pagonBy.length > 0 ? S.pagonFoolText(pagonNames) : S.foolText;
    if (iWon) return pagonWinMe ? S.pagonWinText(foolName) : S.winText(foolName);
    return pagonBy.length > 0 ? S.pagonNeutralText(pagonNames, foolName) : S.neutralText(foolName);
  });
  const reward = $derived(app.lastReward);
  const uiScale = $derived(app.uiScale / 100);
</script>

<svelte:window onkeydown={onKeydown} onpointermove={onWindowPointerMove} onpointerup={onWindowPointerUp} onpointercancel={onWindowPointerCancel} />

<section class="durak-screen">
  <GameTopBar />

  <div class="durak-stage">
    <div class="opponents" aria-label={app.language === 'ru' ? 'Соперники' : 'Opponents'}>
      {#each opponents as player (player.id)}
        {@const active = seatIsActive(player)}
        <div
          class="opponent"
          class:active
          class:defending={isPlaying && player.id === snap.defenderId}
          class:out={snap.winnerIds.includes(player.id)}
          class:away={!player.connected}
          aria-label={S.opponentAria(shownName(player.name), player.cardCount, active)}
        >
          <span class="opp-avatar" style={`background:${avatarGradient(player.id)}`}>{initials(shownName(player.name))}</span>
          <span class="opp-name">{shownName(player.name)}</span>
          <span class="opp-cards"><Icon name="cards" size={12} /> {player.cardCount}</span>
          {#if pagonBy.includes(player.id)}<span class="opp-pagon" title={S.pagonBadgeTitle} aria-label={S.pagonBadgeTitle}>6</span>{/if}
          {#if active}<i class="active-dot" aria-hidden="true"></i>{/if}
          {#if banterLine && banterLine.botId === player.id}
            <div class="speech-bubble" role="status">{banterText(banterLine)}</div>
          {/if}
        </div>
      {/each}
    </div>

    <div class="table-zone" data-table-drop class:attack-ready={drag?.moved && !amDefender && legalAttackIds.has(drag.cardId)}>
      <img class="table-photo" src={tableBg} alt="" draggable="false" />
      <div class="table-veil" aria-hidden="true"></div>

      <div class="deck-zone" aria-label={S.deck}>
        <div class="deck-t">
          {#if snap.deckCount > 0}
            {#if snap.trumpCard}
              <div class="trump-peek"><PlayingCard card={snap.trumpCard} interactive={false} /></div>
            {/if}
            {#if snap.deckCount > 1}
              <div class="deck-pile"><PlayingCard faceDown={true} interactive={false} label={S.deck} /></div>
            {/if}
            <span class="deck-badge">{snap.deckCount}</span>
          {:else}
            <div class="deck-empty"><Icon name="deck" size={20} /><span>{S.deckEmpty}</span></div>
          {/if}
        </div>
        {#if snap.trump}
          <div class="trump-label">{S.trumpLabel} <b class:red={isRedSuit(snap.trump)}>{suitSymbol(snap.trump)}</b></div>
        {/if}
      </div>

      <div class="pair-field" class:empty={tableEmpty}>
        {#if tableEmpty}
          <div class="empty-table">
            <strong>{isMyTurn && !amDefender ? (app.language === 'ru' ? 'Твой заход' : 'Your lead') : turnPlayer ? S.waitTurn(shownName(turnPlayer.name)) : (app.language === 'ru' ? 'Стол чист' : 'Table is clear')}</strong>
          </div>
        {:else}
          {#each snap.tablePairs as pair, index (pair.attack.id + ':' + index)}
            {@const mark = markedTargets.get(index)}
            <div
              class="pair-slot"
              class:defended={!!pair.defense}
              class:targeted={!!mark}
              class:drag-over={drag?.moved && drag.overPair === index}
              data-pair-index={index}
            >
              <div class="attack-card"><PlayingCard card={pair.attack} interactive={false} delay={index * 0.5} /></div>
              {#if pair.defense}
                <div class="defense-card"><PlayingCard card={pair.defense} interactive={false} /></div>
              {:else}
                <span class="uncovered-mark" aria-hidden="true"></span>
              {/if}
              {#if mark && selectedCard && !drag?.moved}
                <button
                  class="pair-action"
                  type="button"
                  onclick={() => activateTarget(index)}
                  aria-label={`${mark === 'transfer' ? S.transfer : S.cover} ${cardName(pair.attack)}`}
                >
                  <span><Icon name={mark === 'transfer' ? 'refresh' : 'check'} size={13} /> {mark === 'transfer' ? S.transfer : S.cover} {mark === 'defend' ? cardName(selectedCard) : ''}</span>
                </button>
              {/if}
            </div>
          {/each}
        {/if}
      </div>

      {#if drag?.moved && !amDefender && legalAttackIds.has(drag.cardId)}
        <div class="drop-cue" aria-hidden="true">{app.language === 'ru' ? 'Отпусти — в атаку' : 'Drop to attack'}</div>
      {/if}
    </div>

    <div class="durak-dock">
      {#if showBito || showTake || hint}
        <div class="context-row">
          {#if showBito}
            <button class="ctx-btn bito" type="button" onclick={passBout} disabled={app.busy || offline}>
              <Icon name="check" size={17} /> {S.bito}
            </button>
          {/if}
          {#if showTake}
            <button class="ctx-btn take" type="button" onclick={takeCards} disabled={app.busy || offline}>
              <Icon name="arrow-left" size={17} /> {S.take}
            </button>
          {/if}
          {#if hint}<span class="ctx-hint" aria-live="polite">{hint}</span>{/if}
        </div>
      {/if}

      <div class="hand-scroll">
        <div class="hand" bind:this={handEl} aria-label={app.language === 'ru' ? 'Твоя рука' : 'Your hand'}>
          <div class="hand-inner" style={`--overlap:${handOverlap}px`}>
            {#each sortedHand as card, index (card.id)}
              <div class="hand-slot" class:suggested={suggestedIds.has(card.id)} class:shaking={shake?.id === card.id}>
                <PlayingCard
                  {card}
                  interactive={snap.phase === 'playing'}
                  selected={selectedCardId === card.id}
                  delay={index * 0.65}
                  label={handCardLabel(card)}
                  onclick={() => handleCardClick(card)}
                  onpointerdown={(event) => beginDrag(event, card)}
                />
              </div>
            {:else}
              <div class="empty-hand">{S.emptyHand}</div>
            {/each}
          </div>
        </div>
      </div>
    </div>
  </div>

  {#if drag?.moved}
    {@const dragCard = snap.myHand.find((c) => c.id === drag?.cardId)}
    {#if dragCard}
      <div
        class="drag-ghost"
        class:over-target={!!drag.overPair || drag.overTable}
        style={`left:${drag.x / uiScale}px; top:${drag.y / uiScale}px;`}
        aria-hidden="true"
      >
        <PlayingCard card={dragCard} interactive={false} />
      </div>
    {/if}
  {/if}

  {#if snap.phase === 'finished'}
    <div class="result-overlay" role="dialog" aria-modal="true" aria-labelledby="durak-result-title">
      <div class="result-card" class:win={iWon} class:lose={isFool}>
        <div class="result-emblem"><Icon name={isFool ? 'cards' : iWon ? 'crown' : 'trophy'} size={36} /></div>
        <div class="eyebrow no-line">{S.resultKicker}</div>
        <h2 id="durak-result-title">{resultTitle}</h2>
        {#if pagonBy.length > 0}
          <div class="pagon-stamp" class:against-me={pagonAgainstMe}>
            <b>6</b><span><strong>{S.pagonStamp}</strong><small>{S.pagonStampSub}</small></span>
          </div>
        {/if}
        <p>{resultText}</p>
        {#if reward}
          <div class="reward-box" class:lost={!reward.win}>
            {#if reward.win}
              <div class="reward-main"><span>{S.rewardWin}</span><strong>+{coinLabel(reward.gameCoins)} ₽</strong></div>
              {#if reward.pagonWin}<span class="reward-pagon">{S.pagonBonus}</span>{/if}
            {:else}
              <div class="reward-main lost"><span>{S.rewardNone}</span></div>
            {/if}
            {#if reward.unlocked.length > 0}
              <div class="unlock-list">
                {#each reward.unlocked as id}
                  {@const def = ACHIEVEMENT_BY_ID[id]}
                  {#if def}
                    <div class="unlock-row"><span>{S.unlockedLabel}: <b>{achievementName(id)}</b></span><em>+{coinLabel(def.reward)} ₽</em></div>
                  {/if}
                {/each}
              </div>
            {/if}
          </div>
        {/if}
        {#if app.isHost()}
          <button class="btn btn-primary btn-lg btn-block result-primary" type="button" onclick={rematch} disabled={app.busy}>
            {#if app.busy}<span class="spinner"></span>{:else}<Icon name="refresh" size={19} />{/if} {S.rematch}
          </button>
          <span class="result-hint">{app.kind === 'lan_host' ? S.hintHost : S.hintOffline}</span>
        {:else}
          <div class="result-wait"><span class="spinner"></span> {S.waitRematch(hostPlayer ? shownName(hostPlayer.name) : (app.language === 'ru' ? 'хозяин' : 'the host'))}</div>
        {/if}
        <button class="btn btn-ghost result-exit" type="button" onclick={leaveToMenu}>{S.toMenu}</button>
      </div>
    </div>
  {/if}
</section>

<style>
  .durak-screen {
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100dvh;
    overflow: hidden;
    background: radial-gradient(ellipse at 50% 20%, #1d211c 0%, #0d100e 55%, #060807 100%);
    color: var(--cream);
    isolation: isolate;
  }
  .durak-stage {
    --ck: var(--card-ratio, 1);
    --pair-w: clamp(62px, 9.4vh, 94px);
    --deck-w: clamp(50px, 7.4vh, 68px);
    --hand-w: clamp(76px, 11.4vh, 112px);
    flex: 1;
    min-height: 0;
    width: 100%;
    max-width: 1360px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: calc(54px + var(--safe-top)) calc(16px + var(--safe-right)) calc(8px + var(--safe-bottom)) calc(16px + var(--safe-left));
  }

  .opponents { position: relative; z-index: 45; flex: 0 0 auto; display: flex; flex-wrap: wrap; justify-content: center; align-items: center; gap: 6px; min-height: 46px; padding: 1px 2px 2px; }
  .opponent {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 40px;
    max-width: 190px;
    padding: 4px 9px 4px 4px;
    border: 1px solid rgba(244, 223, 189, 0.12);
    border-radius: 99px;
    background: rgba(10, 14, 12, 0.68);
    box-shadow: 0 5px 14px rgba(0, 0, 0, 0.25), inset 0 1px 0 rgba(255, 255, 255, 0.045);
    backdrop-filter: blur(7px);
    -webkit-backdrop-filter: blur(7px);
    transition: border-color 0.2s ease, opacity 0.2s ease, background 0.2s ease;
    animation: fade-up 0.35s ease both;
  }
  .opponent.active { border-color: rgba(255, 203, 130, 0.7); background: rgba(28, 25, 18, 0.86); box-shadow: 0 0 0 1px rgba(231, 165, 77, 0.12), 0 0 22px rgba(231, 165, 77, 0.16); }
  .opponent.out { opacity: 0.5; }
  .opponent.away { border-style: dashed; opacity: 0.55; }
  .opp-avatar { flex: 0 0 auto; width: 31px; height: 31px; display: grid; place-items: center; border-radius: 50%; border: 1px solid rgba(244, 223, 189, 0.25); color: #fff1d5; font-family: var(--font-display); font-size: 9.5px; letter-spacing: 0.02em; }
  .opp-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: #efe2ce; font-size: 12px; font-weight: 650; line-height: 1.1; }
  .opp-cards { flex: 0 0 auto; display: inline-flex; align-items: center; gap: 3px; height: 23px; padding: 0 7px; border: 1px solid rgba(244, 218, 172, 0.12); border-radius: 99px; background: rgba(5, 9, 7, 0.45); color: #e8bd80; font-family: var(--font-label); font-size: 11px; font-weight: 600; line-height: 1; }
  .opp-cards :global(svg) { opacity: 0.72; }
  .opp-pagon { flex: 0 0 auto; display: inline-grid; place-items: center; width: 22px; height: 22px; border: 1.5px dashed #d98b75; border-radius: 50%; background: rgba(108, 43, 33, 0.38); color: #ffc5af; font-family: Georgia, 'Times New Roman', serif; font-size: 13px; font-weight: 700; line-height: 1; transform: rotate(-8deg); }
  .active-dot { position: absolute; right: 6px; top: -3px; width: 8px; height: 8px; border: 2px solid #161c16; border-radius: 50%; background: #ffc873; box-shadow: 0 0 10px rgba(255, 190, 94, 0.8); animation: active-pulse 1.8s ease-in-out infinite; }
  .speech-bubble {
    position: absolute;
    z-index: 20;
    top: calc(100% + 8px);
    left: 50%;
    transform: translateX(-50%);
    width: max-content;
    max-width: min(250px, 72vw);
    padding: 7px 10px;
    border: 1px solid rgba(255, 210, 145, 0.3);
    border-radius: 11px;
    background: linear-gradient(160deg, #f2e4ca, #d6c19e);
    color: #2c2318;
    font-size: 11.5px;
    font-weight: 550;
    line-height: 1.38;
    text-align: left;
    box-shadow: 0 9px 20px rgba(0, 0, 0, 0.45);
    animation: bubble-in 0.28s cubic-bezier(0.2, 0.8, 0.2, 1) both;
    pointer-events: none;
  }
  .speech-bubble::before { content: ''; position: absolute; top: -5px; left: 50%; width: 9px; height: 9px; background: #f0e1c8; border-left: 1px solid rgba(255, 210, 145, 0.3); border-top: 1px solid rgba(255, 210, 145, 0.3); transform: translateX(-50%) rotate(45deg); }

  .table-zone {
    position: relative;
    flex: 1 1 auto;
    min-height: 180px;
    overflow: hidden;
    border-radius: 23px;
    background: #1a1c18;
    box-shadow: 0 20px 46px rgba(0, 0, 0, 0.55), inset 0 0 0 1px rgba(255, 244, 222, 0.11);
    transition: box-shadow 0.2s ease;
  }
  .table-zone.attack-ready { box-shadow: 0 20px 46px rgba(0, 0, 0, 0.55), 0 0 0 2px rgba(255, 197, 114, 0.55), inset 0 0 0 1px rgba(255, 233, 197, 0.22); }
  .table-photo { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; object-position: center 52%; filter: saturate(0.92) contrast(1.02) brightness(0.94); user-select: none; pointer-events: none; }
  .table-veil { position: absolute; inset: 0; pointer-events: none; background: radial-gradient(ellipse at 50% 48%, rgba(5, 8, 6, 0.06) 0%, rgba(5, 8, 6, 0.16) 50%, rgba(3, 6, 4, 0.55) 100%), linear-gradient(180deg, rgba(4, 7, 5, 0.34) 0%, transparent 22%, transparent 72%, rgba(4, 7, 5, 0.46) 100%); }
  .table-zone::after { content: ''; position: absolute; inset: 0; pointer-events: none; border-radius: inherit; box-shadow: inset 0 0 46px rgba(0, 0, 0, 0.38), inset 0 1px 0 rgba(255, 243, 217, 0.12); }

  .deck-zone { position: absolute; z-index: 3; left: clamp(10px, 2.4vw, 30px); top: 50%; transform: translateY(-50%); display: flex; flex-direction: column; align-items: center; gap: 5px; padding: 8px 8px 7px; border: 1px solid rgba(255, 235, 203, 0.1); border-radius: 13px; background: rgba(7, 11, 9, 0.42); backdrop-filter: blur(5px); -webkit-backdrop-filter: blur(5px); box-shadow: 0 8px 20px rgba(0, 0, 0, 0.28); }
  .deck-t { --deck-w: clamp(50px, 7.4vh, 68px); --ck: var(--card-ratio, 1); position: relative; width: calc(var(--deck-w) * var(--ck) * 1.95); height: calc(var(--deck-w) * var(--ck) * 1.6); }
  .deck-t :global(.playing-card) { --cw: var(--deck-w); }
  .deck-pile { position: absolute; z-index: 2; left: 0; top: 50%; transform: translateY(-50%); filter: drop-shadow(2px 2px 0 rgba(6, 11, 8, 0.65)) drop-shadow(4px 4px 0 rgba(6, 11, 8, 0.42)); }
  .trump-peek { position: absolute; z-index: 1; left: 28%; top: 50%; transform: translateY(-50%) rotate(9deg); filter: drop-shadow(0 4px 6px rgba(0, 0, 0, 0.4)); }
  .deck-badge { position: absolute; z-index: 4; left: calc(var(--deck-w) * var(--ck) * 0.62); top: calc(50% - var(--deck-w) * var(--ck) * 0.86); display: grid; place-items: center; min-width: 27px; height: 27px; padding: 0 6px; border: 2px solid #17261d; border-radius: 99px; background: linear-gradient(180deg, #f4c07a, #d99a45); color: #24170a; font-family: var(--font-label); font-size: 14px; font-weight: 700; line-height: 1; box-shadow: 0 3px 8px rgba(0, 0, 0, 0.42), inset 0 1px 0 rgba(255, 255, 255, 0.35); }
  .deck-empty { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 3px; padding: 4px; border: 1px dashed rgba(241, 216, 173, 0.25); border-radius: 8px; color: #e0d2b9; font-family: var(--font-label); font-size: 8px; letter-spacing: 0.06em; text-align: center; text-transform: uppercase; line-height: 1.25; }
  .trump-label { display: inline-flex; align-items: center; gap: 5px; color: #eadcc3; font-family: var(--font-label); font-size: 9.5px; font-weight: 500; letter-spacing: 0.08em; text-transform: uppercase; white-space: nowrap; text-shadow: 0 1px 6px rgba(0, 0, 0, 0.7); }
  .trump-label b { font-family: Georgia, 'Times New Roman', serif; font-size: 19px; font-weight: 400; line-height: 0.8; color: #f3e1bf; }
  .trump-label b.red { color: #ff9585; }

  .pair-field { position: absolute; inset: 0; z-index: 2; display: flex; flex-wrap: wrap; align-items: center; align-content: center; justify-content: center; gap: 4px clamp(4px, 1vw, 16px); padding: 14px clamp(18px, 4vw, 60px) 14px clamp(108px, 14vw, 200px); pointer-events: none; }
  .pair-field > * { pointer-events: auto; }
  .empty-table { display: flex; flex-direction: column; align-items: center; gap: 4px; max-width: 330px; text-align: center; padding: 9px 15px; border-radius: 13px; background: rgba(6, 10, 8, 0.2); text-shadow: 0 1px 10px rgba(0, 0, 0, 0.7); }
  .empty-table strong { color: #f6e9d4; font-family: var(--font-display); font-size: clamp(19px, 2vw, 26px); font-weight: 400; line-height: 1.12; }
  .empty-table span { color: #ddd0ba; font-size: 11px; line-height: 1.4; max-width: 270px; }
  .pair-slot { position: relative; flex: 0 0 auto; width: calc(var(--pair-w) * var(--ck) * 1.6); height: calc(var(--pair-w) * var(--ck) * 2.02); border-radius: 10px; animation: pair-in 0.25s ease both; pointer-events: auto; }
  .pair-slot :global(.playing-card) { --cw: var(--pair-w); }
  .attack-card { position: absolute; left: 0; top: 0; z-index: 1; pointer-events: none; }
  .defense-card { position: absolute; left: calc(var(--pair-w) * var(--ck) * 0.56); top: calc(var(--pair-w) * var(--ck) * 0.56); z-index: 2; pointer-events: none; filter: drop-shadow(-2px -2px 4px rgba(0, 0, 0, 0.34)); }
  .uncovered-mark { position: absolute; z-index: 3; left: calc(var(--pair-w) * var(--ck) - 8px); top: -5px; width: 17px; height: 17px; display: grid; place-items: center; border: 2px solid #2a2e22; border-radius: 50%; background: linear-gradient(180deg, #ffd491, #dfa04b); color: #261a09; font-family: var(--font-label); font-size: 11px; font-weight: 700; line-height: 1; box-shadow: 0 2px 7px rgba(0, 0, 0, 0.4), 0 0 0 3px rgba(231, 165, 77, 0.12); pointer-events: none; }
  .uncovered-mark::before { content: '!'; }
  .pair-slot.drag-over .attack-card { filter: drop-shadow(0 0 0 rgba(0, 0, 0, 0)) drop-shadow(0 0 14px rgba(255, 196, 105, 0.78)); border-radius: 9px; }
  .pair-slot.drag-over::after { content: ''; position: absolute; inset: -4px -3px -3px -4px; z-index: 4; border: 2px solid var(--amber-light); border-radius: 12px; background: rgba(255, 201, 124, 0.08); box-shadow: 0 0 0 4px rgba(231, 165, 77, 0.12), 0 0 26px rgba(255, 187, 95, 0.3); pointer-events: none; animation: target-breathe 1.7s ease-in-out infinite; }
  .pair-action { position: absolute; inset: -4px -3px -3px -4px; z-index: 8; display: flex; align-items: flex-end; justify-content: center; padding: 0 0 2px; border: 2px solid var(--amber-light); border-radius: 12px; background: linear-gradient(180deg, rgba(255, 202, 124, 0.12), rgba(255, 184, 91, 0.05)); box-shadow: 0 0 0 4px rgba(231, 165, 77, 0.12), 0 0 26px rgba(255, 187, 95, 0.25); color: #2a1908; transition: background 0.15s ease, transform 0.15s ease; animation: target-breathe 1.8s ease-in-out infinite; }
  .pair-action span { display: inline-flex; align-items: center; gap: 3px; padding: 3px 8px; border-radius: 99px; background: linear-gradient(180deg, #ffd18c, #e3a34d); color: #221408; font-family: var(--font-label); font-size: 10px; font-weight: 700; letter-spacing: 0.025em; line-height: 1.15; white-space: nowrap; box-shadow: 0 2px 7px rgba(0, 0, 0, 0.35); }
  .pair-action:hover { background: rgba(255, 202, 124, 0.22); transform: translateY(-2px); }
  .drop-cue { position: absolute; z-index: 6; left: 50%; bottom: 14px; transform: translateX(-50%); padding: 5px 12px; border: 1px solid rgba(255, 209, 146, 0.5); border-radius: 99px; background: rgba(37, 27, 15, 0.9); color: #ffe1b2; font-family: var(--font-label); font-size: 10px; font-weight: 600; letter-spacing: 0.07em; text-transform: uppercase; white-space: nowrap; pointer-events: none; }

  .durak-dock { flex: 0 0 auto; display: flex; flex-direction: column; align-items: center; gap: 3px; min-height: 0; }
  .context-row { display: flex; align-items: center; justify-content: center; flex-wrap: wrap; gap: 6px 11px; min-height: 40px; padding: 1px 4px; }
  .ctx-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    min-height: 42px;
    padding: 0 23px;
    border-radius: 99px;
    font-family: var(--font-label);
    font-size: 14px;
    font-weight: 700;
    letter-spacing: 0.08em;
    line-height: 1;
    text-transform: uppercase;
    transition: transform 0.16s ease, box-shadow 0.16s ease, opacity 0.16s ease;
    animation: ctx-in 0.26s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }
  .ctx-btn:hover:not(:disabled) { transform: translateY(-2px); }
  .ctx-btn:active:not(:disabled) { transform: scale(0.97); }
  .ctx-btn:disabled { opacity: 0.4; cursor: not-allowed; }
  .ctx-btn.bito { border: 1px solid #ffd392; background: linear-gradient(180deg, #f4b661 0%, #dd9941 100%); color: #1c1309; box-shadow: 0 10px 26px rgba(219, 137, 47, 0.26), inset 0 1px 0 rgba(255, 255, 255, 0.38); }
  .ctx-btn.take { border: 1px solid rgba(238, 123, 105, 0.58); background: linear-gradient(180deg, #6f342c 0%, #48221d 100%); color: #ffd0c6; box-shadow: 0 10px 24px rgba(0, 0, 0, 0.35), inset 0 1px 0 rgba(255, 255, 255, 0.09); }
  .ctx-hint { color: #d2c6b3; font-size: 11.5px; font-weight: 500; line-height: 1.35; text-align: center; text-shadow: 0 1px 8px rgba(0, 0, 0, 0.8); }

  .hand-scroll { width: 100%; overflow: visible; }
  .hand { width: 100%; padding: calc(19px + var(--hand-w) * var(--ck) * 0.2) 8px 6px; overflow-x: auto; overflow-y: hidden; scrollbar-width: none; min-height: calc(var(--hand-w) * var(--ck) * 1.42 + 28px); }
  /* width:max-content + auto margins center a short hand, yet keep the first
     card reachable when a large cardScale makes the row wider than the screen. */
  .hand-inner { display: flex; align-items: flex-end; gap: clamp(3px, 0.75vw, 10px); width: max-content; min-width: 0; margin: 0 auto; }
  .hand::-webkit-scrollbar { display: none; }
  .hand :global(.playing-card) { --cw: var(--hand-w); }
  .hand-slot { position: relative; flex: 0 0 auto; display: flex; align-items: flex-end; border-radius: 10px; }
  .hand-slot + .hand-slot { margin-left: calc(-1 * var(--overlap, 0px)); }
  .hand-slot.suggested :global(.playing-card) { box-shadow: 0 0 0 1px rgba(255, 211, 148, 0.72), 0 0 22px rgba(244, 180, 96, 0.38), 0 10px 22px rgba(0, 0, 0, 0.42); }
  .hand-slot.suggested::after { content: ''; position: absolute; left: 50%; bottom: -1px; width: 34%; height: 3px; transform: translateX(-50%); border-radius: 99px; background: #ffca7a; box-shadow: 0 0 10px rgba(255, 190, 94, 0.65); opacity: 0.9; pointer-events: none; animation: hint-breathe 2.1s ease-in-out infinite; }
  .hand-slot.shaking { animation: hand-shake 0.33s cubic-bezier(0.36, 0.07, 0.19, 0.97) both; }
  .hand-slot.shaking :global(.playing-card) { box-shadow: 0 0 0 1px rgba(255, 130, 112, 0.5), 0 0 18px rgba(214, 90, 74, 0.22), 0 8px 18px rgba(0, 0, 0, 0.4); }
  .empty-hand { display: grid; place-items: center; min-height: 90px; color: #c0b6a3; font-size: 12px; text-shadow: 0 1px 8px rgba(0, 0, 0, 0.7); }

  .drag-ghost { position: absolute; z-index: 160; transform: translate(-50%, -58%) rotate(-4deg) scale(1.04); pointer-events: none; filter: drop-shadow(0 16px 17px rgba(0, 0, 0, 0.55)); opacity: 0.97; }
  .drag-ghost :global(.playing-card) { --cw: var(--hand-w, 76px); }
  .drag-ghost.over-target { filter: drop-shadow(0 0 16px rgba(255, 196, 105, 0.62)) drop-shadow(0 16px 17px rgba(0, 0, 0, 0.5)); }

  .result-overlay { position: absolute; inset: 0; z-index: 60; display: flex; align-items: center; justify-content: center; padding: 16px; background: rgba(2, 5, 4, 0.72); backdrop-filter: blur(9px); -webkit-backdrop-filter: blur(9px); animation: fade-in 0.22s ease both; }
  .result-card { width: min(430px, 100%); max-height: 100%; overflow-y: auto; padding: 25px 25px 19px; display: flex; flex-direction: column; align-items: center; text-align: center; border: 1px solid rgba(244, 223, 189, 0.2); border-radius: 22px; background: radial-gradient(ellipse at 50% 0%, rgba(231, 165, 77, 0.14), transparent 48%), linear-gradient(160deg, #1d241e, #0f1411 78%); box-shadow: 0 30px 90px rgba(0, 0, 0, 0.7), inset 0 1px 0 rgba(255, 255, 255, 0.07); animation: modal-in 0.32s cubic-bezier(0.2, 0.8, 0.2, 1) both; scrollbar-width: thin; }
  .result-emblem { display: grid; place-items: center; width: 74px; height: 74px; margin-bottom: 14px; border: 1px solid rgba(244, 211, 154, 0.46); border-radius: 50%; background: radial-gradient(circle at 36% 28%, #8e683c, #3b2b1a 72%); color: #ffe0ac; box-shadow: inset 0 2px 5px rgba(255, 255, 255, 0.14), 0 8px 24px rgba(0, 0, 0, 0.4); }
  .result-card.lose .result-emblem { border-color: rgba(158, 182, 170, 0.35); background: radial-gradient(circle at 36% 28%, #3f5c4e, #1d3027 72%); color: #c5d8cc; }
  .result-card .eyebrow { margin-bottom: 6px; }
  .result-card h2 { font-family: var(--font-display); font-size: clamp(27px, 4vw, 35px); font-weight: 400; line-height: 1.08; color: #f9ecda; }
  .result-card p { max-width: 330px; margin-top: 9px; color: #b8ae9d; font-size: 13px; line-height: 1.58; }
  .pagon-stamp { display: inline-flex; align-items: center; gap: 7px; margin-top: 8px; padding: 4px 12px 4px 7px; border: 2px dashed rgba(226, 129, 105, 0.75); border-radius: 10px; background: rgba(108, 44, 34, 0.22); color: #f0b8a1; transform: rotate(-1.5deg); text-align: left; }
  .pagon-stamp > b { display: grid; place-items: center; width: 36px; height: 36px; border: 1px solid rgba(240, 155, 130, 0.55); border-radius: 50%; font-family: Georgia, 'Times New Roman', serif; font-size: 26px; font-weight: 700; line-height: 1; }
  .pagon-stamp > span { display: flex; flex-direction: column; gap: 1px; line-height: 1.1; }
  .pagon-stamp strong { font-family: var(--font-label); font-size: 12px; font-weight: 700; letter-spacing: 0.16em; }
  .pagon-stamp small { color: #c69180; font-family: var(--font-label); font-size: 8px; letter-spacing: 0.04em; text-transform: uppercase; }
  .pagon-stamp.against-me { opacity: 0.86; }
  .reward-box { width: 100%; margin-top: 12px; padding: 8px 10px; border: 1px solid rgba(244, 223, 189, 0.11); border-radius: 11px; background: rgba(5, 9, 7, 0.32); display: flex; flex-direction: column; gap: 5px; }
  .reward-main { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; color: #b5ab98; font-family: var(--font-label); font-size: 9.5px; font-weight: 500; letter-spacing: 0.06em; text-transform: uppercase; }
  .reward-main strong { color: #ffd28e; font-family: var(--font-label); font-size: 16px; font-weight: 600; letter-spacing: 0.01em; white-space: nowrap; }
  .reward-main.lost { justify-content: center; color: #8e8779; }
  .reward-pagon { color: #c69683; font-family: var(--font-label); font-size: 9px; text-align: left; }
  .unlock-list { display: flex; flex-direction: column; gap: 3px; border-top: 1px solid rgba(244, 223, 189, 0.08); padding-top: 5px; }
  .unlock-row { display: flex; justify-content: space-between; gap: 8px; color: #c8bca8; font-size: 10px; line-height: 1.35; text-align: left; }
  .unlock-row b { color: #f2d39c; font-weight: 600; }
  .unlock-row em { color: #e4bd80; font-family: var(--font-label); font-size: 9.5px; font-style: normal; white-space: nowrap; }
  .result-primary { margin-top: 20px; min-height: 52px; }
  .result-hint { margin-top: 8px; color: #777164; font-size: 10.5px; line-height: 1.4; }
  .result-wait { display: flex; align-items: center; justify-content: center; gap: 8px; margin-top: 20px; padding: 10px 12px; border: 1px solid var(--line); border-radius: 10px; color: #c9bda8; font-size: 11.5px; line-height: 1.4; }
  .result-wait .spinner { width: 15px; height: 15px; }
  .result-exit { margin-top: 9px; color: #9e9687; font-size: 11px; }

  @keyframes active-pulse { 0%, 100% { transform: scale(0.9); opacity: 0.7; } 50% { transform: scale(1.15); opacity: 1; } }
  @keyframes pair-in { from { opacity: 0; transform: translateY(8px) scale(0.95); } to { opacity: 1; transform: translateY(0) scale(1); } }
  @keyframes bubble-in { from { opacity: 0; transform: translate(-50%, -5px) scale(0.92); } to { opacity: 1; transform: translate(-50%, 0) scale(1); } }
  @keyframes target-breathe { 0%, 100% { box-shadow: 0 0 0 4px rgba(231, 165, 77, 0.12), 0 0 22px rgba(255, 187, 95, 0.24); } 50% { box-shadow: 0 0 0 6px rgba(231, 165, 77, 0.16), 0 0 31px rgba(255, 187, 95, 0.38); } }
  @keyframes hint-breathe { 0%, 100% { opacity: 0.55; } 50% { opacity: 1; } }
  @keyframes ctx-in { from { opacity: 0; transform: translateY(5px) scale(0.95); } to { opacity: 1; transform: translateY(0) scale(1); } }
  @keyframes hand-shake { 10%, 90% { transform: translateX(-2px) rotate(-1deg); } 20%, 80% { transform: translateX(4px) rotate(1deg); } 30%, 50%, 70% { transform: translateX(-6px) rotate(-1.5deg); } 40%, 60% { transform: translateX(6px) rotate(1.5deg); } }

  @media (max-width: 900px) {
    .durak-stage { --pair-w: clamp(56px, 8.3vh, 74px); --deck-w: clamp(46px, 6.6vh, 58px); padding-left: 10px; padding-right: 10px; }
    .pair-field { padding-left: 104px; padding-right: 16px; }
    .deck-zone { left: 10px; padding: 6px 6px 5px; }
    .deck-t { --deck-w: clamp(46px, 6.6vh, 58px); }
    .opp-name { font-size: 11px; }
  }
  @media (max-width: 640px) {
    .durak-stage { --pair-w: clamp(49px, 6.9dvh, 60px); --deck-w: clamp(36px, 5.1dvh, 45px); --hand-w: clamp(56px, 14.8vw, 70px); gap: 4px; padding: calc(48px + var(--safe-top)) calc(7px + var(--safe-right)) calc(4px + var(--safe-bottom)) calc(7px + var(--safe-left)); }
    .opponents { gap: 4px; min-height: 38px; padding: 0 1px 1px; }
    .opponent { min-height: 35px; padding: 3px 7px 3px 3px; gap: 4px; }
    .opp-avatar { width: 26px; height: 26px; font-size: 8px; }
    .opp-name { font-size: 10.5px; max-width: 74px; }
    .opp-cards { height: 20px; padding: 0 5px; gap: 2px; font-size: 9.5px; }
    .opp-cards :global(svg) { width: 10px; height: 10px; }
    .opp-pagon { width: 18px; height: 18px; font-size: 11px; border-width: 1px; }
    .active-dot { width: 7px; height: 7px; right: 4px; top: -2px; }
    .speech-bubble { font-size: 10.5px; padding: 6px 8px; max-width: 68vw; }
    .table-zone { border-radius: 18px; min-height: 150px; }
    .deck-zone { left: 6px; padding: 4px 4px 3px; gap: 3px; border-radius: 10px; }
    .deck-t { --deck-w: clamp(36px, 5.1dvh, 45px); }
    .deck-badge { min-width: 21px; height: 21px; font-size: 10.5px; border-width: 1.5px; }
    .trump-label { font-size: 7.5px; gap: 3px; letter-spacing: 0.04em; }
    .trump-label b { font-size: 15px; }
    .deck-empty { font-size: 6.5px; gap: 1px; }
    .deck-empty :global(svg) { width: 15px; height: 15px; }
    .pair-field { padding: 10px 12px 10px 92px; gap: 2px 2px; }
    .empty-table { max-width: 230px; padding: 7px 9px; gap: 3px; }
    .empty-table strong { font-size: 18px; }
    .empty-table span { font-size: 9.5px; line-height: 1.35; }
    .uncovered-mark { width: 14px; height: 14px; left: calc(var(--pair-w) * var(--ck) - 7px); top: -4px; font-size: 9px; border-width: 1.5px; }
    .pair-action span { font-size: 8px; padding: 2px 5px; gap: 2px; }
    .pair-action span :global(svg) { width: 10px; height: 10px; }
    .drop-cue { font-size: 8.5px; bottom: 9px; padding: 4px 9px; }
    .context-row { min-height: 35px; gap: 4px 7px; padding: 0 3px; }
    .ctx-btn { min-height: 37px; padding: 0 18px; font-size: 12px; gap: 5px; }
    .ctx-hint { flex: 1 1 100%; font-size: 9.5px; line-height: 1.28; }
    .hand { padding-left: 5px; padding-right: 5px; padding-bottom: 5px; }
    .hand-inner { gap: 2px; }
    .hand-footnote { display: none; }
    .result-card { padding: 22px 17px 16px; border-radius: 19px; }
    .result-emblem { width: 62px; height: 62px; margin-bottom: 11px; }
    .result-emblem :global(svg) { width: 29px; height: 29px; }
    .result-card h2 { font-size: 26px; }
    .result-card p { font-size: 12px; }
    .pagon-stamp { margin-top: 6px; padding: 3px 10px 3px 5px; }
    .pagon-stamp > b { width: 31px; height: 31px; font-size: 22px; }
    .pagon-stamp strong { font-size: 10.5px; }
    .reward-box { margin-top: 9px; padding: 7px 8px; }
    .reward-main { font-size: 8.5px; }
    .reward-main strong { font-size: 14px; }
    .result-primary { min-height: 50px; margin-top: 17px; }
  }
  @media (max-height: 650px) and (min-width: 641px) {
    .durak-stage { --pair-w: clamp(46px, 7vh, 60px); --deck-w: clamp(40px, 5.9vh, 50px); --hand-w: clamp(58px, 13vh, 76px); gap: 2px; padding-top: calc(46px + var(--safe-top)); padding-bottom: 3px; }
    .opponent { min-height: 35px; padding: 3px 8px 3px 3px; }
    .opp-avatar { width: 27px; height: 27px; font-size: 8.5px; }
    .opp-name { font-size: 11px; }
    .table-zone { min-height: 130px; }
    .pair-field { padding-top: 8px; padding-bottom: 8px; }
    .deck-zone { padding: 5px 6px 4px; }
    .deck-t { --deck-w: clamp(40px, 5.9vh, 50px); }
    .empty-table { gap: 1px; padding: 4px 10px; }
    .empty-table strong { font-size: 18px; }
    .empty-table span { font-size: 9px; }
    .context-row { min-height: 33px; }
    .ctx-btn { min-height: 33px; padding: 0 17px; font-size: 11.5px; }
    .ctx-hint { font-size: 10px; }
    .hand { padding-top: calc(16px + var(--hand-w) * var(--ck) * 0.15); min-height: calc(var(--hand-w) * var(--ck) * 1.42 + 20px); }
  }
  @media (max-height: 680px) and (max-width: 640px) {
    .durak-stage { --hand-w: clamp(50px, 13vw, 62px); --pair-w: clamp(43px, 6dvh, 50px); --deck-w: clamp(33px, 4.8dvh, 40px); padding-top: calc(45px + var(--safe-top)); }
    .deck-t { --deck-w: clamp(33px, 4.8dvh, 40px); }
    .opponents { min-height: 34px; }
    .table-zone { min-height: 118px; }
    .pair-field { padding-top: 6px; padding-bottom: 6px; }
    .empty-table { padding: 3px 6px; }
    .empty-table strong { font-size: 16px; }
    .empty-table span { display: none; }
    .hand { padding-bottom: 3px; }
  }
</style>
