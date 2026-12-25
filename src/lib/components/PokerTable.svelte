<script lang="ts">
  import { onDestroy } from 'svelte';
  import GameTopBar from './GameTopBar.svelte';
  import Icon from './Icon.svelte';
  import PlayingCard from './PlayingCard.svelte';
  import { app } from '../state.svelte';
  import { TABLE_IMAGES } from '../tables';
  import { avatarGradient, cardLabel, displayPlayerName, initials, plural, sortPokerHand } from '../format';
  import type { BanterLine, Card, GameSnapshot, PlayerPublic } from '../types';
  import { playSound } from '../sound';
  import { ACHIEVEMENT_BY_ID } from '../achievements';

  const ru = {
    joker: 'Джокер', boardAria: 'Общие карты', yourCards: 'Твои карманные карты', pot: 'Банк',
    fold: 'Фолд', check: 'Чек', call: (v: string) => `Колл ${v}`, callAllin: (v: string) => `Колл ${v} — олл-ин`, raise: 'Рейз',
    raiseTitle: 'Поднять ставку', raiseKicker: 'Твоя ставка', yourStack: 'Твой стек', streetBet: 'Ставка на улице',
    raiseTo: 'Рейз до', chipsOnStreet: 'фишек на улице', minimum: (v: string) => `минимум ${v}`, allinMax: (v: string) => `ва-банк ${v}`,
    halfPot: '½ банка', bank: 'Банк', allin: 'Ва-банк', cancel: 'Отмена', raiseBtn: (v: string) => `Рейз до ${v}`,
    waiting: (name: string) => `Ходит ${name}…`, folded: 'Ты сбросил карты', allIn: 'Ты в олл-ине — ждём вскрытия', out: 'Ты вне игры', yourTurn: 'Твой ход',
    foldedShort: 'сброс', allInShort: 'олл-ин', waitHand: 'Ждём хозяина стола…',
    handWon: 'Раздача окончена', splitPot: 'Банк разделён', takesPot: (name: string) => `${name} забирает банк`,
    nextHand: 'Следующая раздача', rematch: 'Реванш', rematchShort: 'Реванш',
    hostWait: 'Ждём хозяина…', stack: 'Стек', bet: (v: string) => `ставка ${v}`, foldedCard: 'карты сброшены', inPlay: 'в игре', outOfPlay: 'вне игры', potYours: 'банк твой',
    opponentAria: (name: string, stack: string, active: boolean) => `${name}, стек ${stack}, ${active ? 'ходит' : 'ждёт'}`,
    resultKicker: 'Турнир окончен', winTitle: 'Стол твой!', loseTitle: 'В этот раз не твоя',
    rewardWin: 'Награда за турнир', rewardNone: 'В этот раз без награды', unlockedLabel: 'Новая ачивка',
    winText: 'Ты собрал все фишки за столом. Красиво!', loseText: (winner: string) => `${winner} забирает всё. Не везёт в картах — повезёт в следующей партии.`,
    noWinner: 'Фишки посчитаны. Победитель уже известен.', handsPlayed: 'раздач сыграно', yourTotal: 'твой итог',
    hintHost: 'Гости останутся за столом — новая партия начнётся сразу.', hintOffline: 'Все снова получают по 1 000 фишек. Погнали.',
    waitRematch: (host: string) => `Ждём, пока ${host} начнёт реванш…`, hostFallback: 'хозяин', toMenu: 'В меню',
    cardsLeft: (n: number) => `${n} ${plural(n, ['карта', 'карты', 'карт'])}`,
  };
  const en = {
    joker: 'Joker', boardAria: 'Community cards', yourCards: 'Your hole cards', pot: 'Pot',
    fold: 'Fold', check: 'Check', call: (v: string) => `Call ${v}`, callAllin: (v: string) => `Call ${v} — all-in`, raise: 'Raise',
    raiseTitle: 'Raise the bet', raiseKicker: 'Your bet', yourStack: 'Your stack', streetBet: 'Bet on this street',
    raiseTo: 'Raise to', chipsOnStreet: 'chips on the street', minimum: (v: string) => `minimum ${v}`, allinMax: (v: string) => `all-in ${v}`,
    halfPot: '½ pot', bank: 'Pot', allin: 'All-in', cancel: 'Cancel', raiseBtn: (v: string) => `Raise to ${v}`,
    waiting: (name: string) => `${name} is thinking…`, folded: 'You folded', allIn: 'You are all-in — waiting for showdown', out: 'You are out of the game', yourTurn: 'Your turn',
    foldedShort: 'folded', allInShort: 'all-in', waitHand: 'Waiting for the host…',
    handWon: 'Hand over', splitPot: 'Pot split', takesPot: (name: string) => `${name} takes the pot`,
    nextHand: 'Next hand', rematch: 'Rematch', rematchShort: 'Rematch',
    hostWait: 'Waiting for the host…', stack: 'Stack', bet: (v: string) => `bet ${v}`, foldedCard: 'cards folded', inPlay: 'in play', outOfPlay: 'out', potYours: 'pot is yours',
    opponentAria: (name: string, stack: string, active: boolean) => `${name}, stack ${stack}, ${active ? 'active' : 'waiting'}`,
    resultKicker: 'Tournament over', winTitle: 'The table is yours!', loseTitle: 'Not your night',
    rewardWin: 'Tournament reward', rewardNone: 'No reward this time', unlockedLabel: 'New achievement',
    winText: 'You collected every chip at the table. Beautiful.', loseText: (winner: string) => `${winner} takes it all. Cards were cold — next game they’ll be hot.`,
    noWinner: 'Chips are counted. The winner is known.', handsPlayed: 'hands played', yourTotal: 'your stack',
    hintHost: 'Guests stay at the table — the new game starts right away.', hintOffline: 'Everyone gets 1,000 chips again. Let’s go.',
    waitRematch: (host: string) => `Waiting for ${host} to start a rematch…`, hostFallback: 'the host', toMenu: 'Main menu',
    cardsLeft: (n: number) => `${n} card${n === 1 ? '' : 's'}`,
  };
  const S = $derived(app.language === 'ru' ? ru : en);
  function fmt(value: number) {
    return new Intl.NumberFormat(app.language === 'ru' ? 'ru-RU' : 'en-US').format(value);
  }

  const snap = $derived(app.snapshot as GameSnapshot);
  const poker = $derived(snap.poker!);
  const meId = $derived(app.selfId);
  const players = $derived(snap.players);
  const me = $derived(players.find((p) => p.id === meId) ?? null);
  const opponents = $derived(players.filter((p) => p.id !== meId));
  const turnPlayer = $derived(players.find((p) => p.id === snap.turnId) ?? null);
  const isMyTurn = $derived(snap.phase === 'playing' && snap.turnId === meId);
  const isHandOver = $derived(snap.phase === 'hand_over');
  const isFinished = $derived(snap.phase === 'finished');
  const myCards = $derived(sortPokerHand(snap.myHand));
  const community = $derived(poker?.community ?? []);
  const isHost = $derived(app.isHost());
  const offline = $derived(app.kind === 'lan_client' && app.connection !== 'online');
  const canRaise = $derived(isMyTurn && poker.maxRaiseTo > 0 && poker.minRaiseTo > 0);
  const toCall = $derived(poker?.toCall ?? 0);
  const revealMap = $derived.by(() => {
    const map = new Map<string, Card[]>();
    for (const hand of snap.revealedHands) map.set(hand.playerId, hand.cards);
    return map;
  });
  const winner = $derived(players.find((p) => p.id === snap.winnerIds[0]) ?? null);
  const iWonTournament = $derived(isFinished && snap.winnerIds.includes(meId));
  const tableBg = $derived(TABLE_IMAGES[app.activeTableTheme]);
  function shownName(name: string) {
    return displayPlayerName(name, app.language);
  }
  function englishNames(text: string) {
    return text.replace(/Васян/g, 'Vasyan').replace(/Серёга/g, 'Seryoga').replace(/Мастер/g, 'Master');
  }
  const handWinnersNames = $derived(
    (poker?.handWinners ?? []).map((id) => {
      const player = players.find((p) => p.id === id);
      return player ? shownName(player.name) : null;
    }).filter(Boolean).join(' & '),
  );
  const handResultText = $derived(
    app.language === 'ru'
      ? poker?.handResult ?? ''
      : englishNames(poker?.handResultEn ?? poker?.handResult ?? ''),
  );

  let selectedRaiseOpen = $state(false);
  let raiseTarget = $state(0);
  let banterLine = $state<BanterLine | null>(null);
  let lastBanterSeen = 0;
  let banterTimer: ReturnType<typeof setTimeout> | null = null;

  const minRaise = $derived(poker?.minRaiseTo ?? 0);
  const maxRaise = $derived(poker?.maxRaiseTo ?? 0);
  const raiseFill = $derived(maxRaise > minRaise ? Math.max(0, Math.min(100, ((raiseTarget - minRaise) / (maxRaise - minRaise)) * 100)) : 100);
  const halfPotTarget = $derived.by(() => {
    if (!poker) return 0;
    return Math.min(maxRaise, Math.max(minRaise, poker.currentBet + Math.max(poker.minRaise, Math.round(poker.pot * 0.5))));
  });
  const potTarget = $derived.by(() => {
    if (!poker) return 0;
    return Math.min(maxRaise, Math.max(minRaise, poker.currentBet + Math.max(poker.minRaise, poker.pot)));
  });
  const raiseStep = $derived.by(() => Math.max(1, Math.min(10, poker?.smallBlind || 10)));
  const callLabel = $derived.by(() => {
    if (!me) return S.call('0');
    if (poker.canCheck) return S.check;
    const stack = me.stack ?? 0;
    if (toCall >= stack) return S.callAllin(fmt(stack));
    return S.call(fmt(toCall));
  });
  const statusLine = $derived.by(() => {
    if (isFinished || isHandOver) return '';
    if (isMyTurn) return S.yourTurn;
    if (me?.folded) return S.folded;
    if (me?.allIn) return S.allIn;
    if (me?.eliminated || ((me?.stack ?? 0) === 0 && !isFinished)) return S.out;
    if (turnPlayer) return S.waiting(shownName(turnPlayer.name));
    return '';
  });
  const myStackSub = $derived(
    me && me.currentBet > 0 && snap.phase === 'playing' ? S.bet(fmt(me.currentBet))
      : me?.folded ? S.foldedCard
      : (me?.eliminated || (me?.stack ?? 0) === 0) ? S.outOfPlay
      : (isHandOver || isFinished) && poker.handWinners.includes(meId) ? S.potYours
      : S.inPlay,
  );

  $effect(() => {
    if (!isMyTurn) selectedRaiseOpen = false;
    if (selectedRaiseOpen) raiseTarget = Math.min(Math.max(raiseTarget || minRaise, minRaise), maxRaise);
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
  });

  function openRaise() {
    if (!canRaise || offline || app.busy) return;
    raiseTarget = minRaise;
    selectedRaiseOpen = true;
    playSound('click');
  }
  function setRaisePoint(preset: 'half' | 'pot' | 'allin') {
    if (preset === 'half') raiseTarget = halfPotTarget;
    else if (preset === 'pot') raiseTarget = potTarget;
    else raiseTarget = maxRaise;
    playSound('select');
  }
  async function act(action: 'check' | 'call' | 'fold') {
    if (!isMyTurn || offline || app.busy) return;
    playSound(action === 'check' ? 'click' : 'chip');
    await app.send({ type: 'poker_action', action });
  }
  async function confirmRaise() {
    if (!canRaise || offline || app.busy) return;
    const amount = Math.min(maxRaise, Math.max(minRaise, Math.round(raiseTarget)));
    selectedRaiseOpen = false;
    playSound('chip');
    await app.send({ type: 'poker_action', action: 'raise', amount });
  }
  async function nextHand() {
    playSound('deal');
    await app.nextHand();
  }
  async function rematch() {
    playSound('click');
    await app.rematch();
  }
  async function leaveToMenu() {
    await app.leaveSession();
  }
  function seatIsActive(player: PlayerPublic) {
    return snap.phase === 'playing' && player.id === snap.turnId;
  }
  function banterText(line: BanterLine) {
    return app.language === 'ru' ? line.textRu : line.textEn;
  }
  function holeLabel(card: Card) {
    return card.joker ? S.joker : `${cardLabel(card)}, ${S.yourCards.toLowerCase()}`;
  }
  function opponentNote(player: PlayerPublic) {
    if (snap.phase === 'playing' && player.folded) return S.foldedShort;
    if (snap.phase === 'playing' && player.allIn) return S.allInShort;
    return '';
  }
  const resultText = $derived.by(() => {
    if (iWonTournament) return S.winText;
    if (winner) return S.loseText(shownName(winner.name));
    return S.noWinner;
  });
  const reward = $derived(app.lastReward);
  function achievementName(id: string) {
    return ACHIEVEMENT_BY_ID[id]?.name[app.language] ?? id;
  }
  const uiScale = $derived(app.uiScale / 100);
</script>

<svelte:window onkeydown={(event) => { if (event.key === 'Escape') selectedRaiseOpen = false; }} />

<section class="poker-screen">
  <GameTopBar />

  <div class="poker-stage">
    <div class="opponents" aria-label={app.language === 'ru' ? 'Соперники' : 'Opponents'}>
      {#each opponents as player (player.id)}
        {@const active = seatIsActive(player)}
        {@const revealed = revealMap.get(player.id)}
        {@const note = opponentNote(player)}
        <div
          class="opponent"
          class:active
          class:folded={player.folded && snap.phase === 'playing'}
          class:out={player.eliminated || snap.winnerIds.includes(player.id)}
          class:winner={(isHandOver || isFinished) && poker.handWinners.includes(player.id)}
          class:away={!player.connected}
          aria-label={S.opponentAria(shownName(player.name), fmt(player.stack ?? 0), active)}
        >
          <span class="opp-avatar" style={`background:${avatarGradient(player.id)}`}>{initials(shownName(player.name))}</span>
          <span class="opp-copy">
            <span class="opp-top">
              <span class="opp-name">{shownName(player.name)}</span>
              {#if note}<small class="opp-note">{note}</small>{/if}
            </span>
            <span class="opp-bottom">
              <span class="opp-stack"><Icon name="chip" size={12} /> {fmt(player.stack ?? 0)}</span>
              {#if revealed}
                <span class="opp-reveal">
                  {#each revealed as card, i (card.id)}
                    <span class="opp-reveal-card" style={`--i:${i}`}><PlayingCard card={card} width={25} interactive={false} /></span>
                  {/each}
                </span>
              {:else if !player.folded && player.cardCount > 0}
                <span class="opp-cards"><Icon name="cards" size={12} /> {player.cardCount}</span>
              {/if}
            </span>
          </span>
          {#if active}<i class="active-dot" aria-hidden="true"></i>{/if}
          {#if banterLine && banterLine.botId === player.id}
            <div class="speech-bubble" role="status">{banterText(banterLine)}</div>
          {/if}
        </div>
      {/each}
    </div>

    <div class="poker-table-zone">
      <img class="table-photo" src={tableBg} alt="" draggable="false" />
      <div class="table-veil" aria-hidden="true"></div>

      <div class="pot-badge" aria-label={`${S.pot} ${fmt(poker.pot)}`}>
        <span>{S.pot}</span><strong>{fmt(poker.pot)}</strong>
      </div>

      <div class="board-area" aria-label={S.boardAria}>
        <div class="board-row">
          {#each Array(5) as _, index}
            {#if community[index]}
              <div class="board-card" style={`--i:${index}`}>
                <PlayingCard card={community[index]} interactive={false} />
              </div>
            {:else}
              <span class="board-slot" aria-hidden="true"></span>
            {/if}
          {/each}
        </div>
      </div>
    </div>

    <div class="poker-dock">
      {#if isHandOver}
        <div class="hand-over-bar">
          <div class="hand-over-copy">
            <span class="hand-over-kicker">
              <Icon name="trophy" size={13} />
              {poker.handWinners.length > 1 ? S.splitPot : handWinnersNames ? S.takesPot(handWinnersNames) : S.handWon}
            </span>
            <p>{handResultText}</p>
          </div>
          {#if isHost}
            <div class="hand-over-actions">
              <button class="btn btn-primary btn-sm" type="button" onclick={nextHand} disabled={app.busy}>
                <Icon name="play" size={15} /> {S.nextHand}
              </button>
              <button class="btn btn-ghost btn-sm" type="button" onclick={rematch} disabled={app.busy}>
                <Icon name="refresh" size={15} /> {S.rematchShort}
              </button>
            </div>
          {:else}
            <div class="hand-over-wait"><span class="spinner"></span> {S.hostWait}</div>
          {/if}
        </div>
      {:else if isMyTurn}
        <div class="poker-actions">
          <button class="btn pa-btn pa-fold" type="button" onclick={() => act('fold')} disabled={app.busy || offline}>
            <Icon name="close" size={16} /> {S.fold}
          </button>
          <button
            class="btn pa-btn"
            class:btn-primary={poker.canCheck}
            class:btn-secondary={!poker.canCheck}
            type="button"
            onclick={() => act(poker.canCheck ? 'check' : 'call')}
            disabled={app.busy || offline || app.busy}
          >
            <Icon name={poker.canCheck ? 'check' : 'chip'} size={17} /> {callLabel}
          </button>
          {#if canRaise}
            <button class="btn btn-primary pa-btn pa-raise" type="button" onclick={openRaise} disabled={app.busy || offline}>
              <Icon name="plus" size={17} /> {S.raise}
            </button>
          {/if}
        </div>
      {:else if !isFinished && statusLine}
        <div class="wait-line" aria-live="polite">
          {#if snap.phase === 'playing' && !me?.folded && !me?.allIn}<span class="thinking-dots" aria-hidden="true"><i></i><i></i><i></i></span>{/if}
          <span>{statusLine}</span>
        </div>
      {/if}

      <div class="poker-hole-row">
        <div class="my-hole-cards" class:folded={me?.folded} class:my-turn={isMyTurn} class:winning={(isHandOver || isFinished) && poker.handWinners.includes(meId)} aria-label={S.yourCards}>
          {#if myCards.length > 0}
            {#each myCards as card, index (card.id)}
              <PlayingCard card={card} interactive={false} delay={index * 1.1} label={holeLabel(card)} />
            {/each}
          {:else}
            <div class="hole-empty"><span>♠</span><small>{app.language === 'ru' ? 'Карты придут после раздачи' : 'Your cards arrive after the deal'}</small></div>
          {/if}
        </div>
        {#if me}
          <div class="my-stack" class:stack-empty={(me.stack ?? 0) === 0}>
            <span class="stack-caption">{S.stack}</span>
            <strong><Icon name="chip" size={16} /> {fmt(me.stack ?? 0)}</strong>
            <span class="stack-sub">{myStackSub}</span>
          </div>
        {/if}
      </div>
    </div>
  </div>

  {#if isFinished}
    <div class="result-overlay" role="dialog" aria-modal="true" aria-labelledby="poker-result-title">
      <div class="result-card" class:win={iWonTournament} class:lose={!iWonTournament}>
        <div class="result-emblem"><Icon name={iWonTournament ? 'trophy' : 'cards'} size={35} /></div>
        <div class="eyebrow no-line">{S.resultKicker}</div>
        <h2 id="poker-result-title">{iWonTournament ? S.winTitle : S.loseTitle}</h2>
        <p>{resultText}</p>
        {#if reward}
          <div class="reward-box" class:lost={!reward.win}>
            {#if reward.win}
              <div class="reward-main"><span>{S.rewardWin}</span><strong>+{fmt(reward.gameCoins)} ₽</strong></div>
            {:else}
              <div class="reward-main lost"><span>{S.rewardNone}</span></div>
            {/if}
            {#if reward.unlocked.length > 0}
              <div class="unlock-list">
                {#each reward.unlocked as id}
                  {@const def = ACHIEVEMENT_BY_ID[id]}
                  {#if def}<div class="unlock-row"><span>{S.unlockedLabel}: <b>{achievementName(id)}</b></span><em>+{fmt(def.reward)} ₽</em></div>{/if}
                {/each}
              </div>
            {/if}
          </div>
        {/if}
        <div class="result-stats">
          <span><b>{poker.handNo}</b> {S.handsPlayed}</span><i></i><span><b>{fmt(me?.stack ?? 0)}</b> {S.yourTotal}</span>
        </div>
        {#if isHost}
          <button class="btn btn-primary btn-lg btn-block result-primary" type="button" onclick={rematch} disabled={app.busy}>
            {#if app.busy}<span class="spinner"></span>{:else}<Icon name="refresh" size={19} />{/if} {S.rematch}
          </button>
          <span class="result-hint">{app.kind === 'lan_host' ? S.hintHost : S.hintOffline}</span>
        {:else}
          <div class="result-wait"><span class="spinner"></span> {S.waitRematch(players.find((p) => p.id === 'host') ? shownName(players.find((p) => p.id === 'host')!.name) : S.hostFallback)}</div>
        {/if}
        <button class="btn btn-ghost result-exit" type="button" onclick={leaveToMenu}>{S.toMenu}</button>
      </div>
    </div>
  {/if}

  {#if selectedRaiseOpen && canRaise}
    <div class="overlay raise-overlay" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) selectedRaiseOpen = false; }}>
      <div class="modal-card raise-sheet" role="dialog" aria-modal="true" aria-labelledby="raise-title">
        <div class="modal-head">
          <div>
            <div class="eyebrow">{S.raiseKicker}</div>
            <h2 class="modal-title" id="raise-title">{S.raiseTitle}</h2>
          </div>
          <button class="modal-close" type="button" onclick={() => (selectedRaiseOpen = false)} aria-label={S.cancel}>
            <Icon name="close" size={19} />
          </button>
        </div>
        <div class="raise-summary">
          <div><span>{S.bank}</span><b>{fmt(poker.pot)}</b></div>
          <div><span>{S.yourStack}</span><b>{fmt(me?.stack ?? 0)}</b></div>
          <div><span>{S.streetBet}</span><b>{fmt(poker.currentBet)}</b></div>
        </div>
        <div class="raise-target-display">
          <span>{S.raiseTo}</span><strong>{fmt(raiseTarget)}</strong><small>{S.chipsOnStreet}</small>
        </div>
        <input
          class="raise-slider"
          type="range"
          min={minRaise}
          max={maxRaise}
          step={raiseStep}
          bind:value={raiseTarget}
          aria-label={S.raiseTitle}
          style={`--fill:${raiseFill}%`}
        />
        <div class="raise-bounds"><span>{S.minimum(fmt(minRaise))}</span><span>{S.allinMax(fmt(maxRaise))}</span></div>
        <div class="raise-quick">
          <button type="button" class:active={raiseTarget === halfPotTarget} onclick={() => setRaisePoint('half')}>
            <b>{S.halfPot}</b><small>{fmt(halfPotTarget)}</small>
          </button>
          <button type="button" class:active={raiseTarget === potTarget} onclick={() => setRaisePoint('pot')}>
            <b>{S.bank}</b><small>{fmt(potTarget)}</small>
          </button>
          <button type="button" class:active={raiseTarget === maxRaise} onclick={() => setRaisePoint('allin')}>
            <b>{S.allin}</b><small>{fmt(maxRaise)}</small>
          </button>
        </div>
        <div class="raise-actions">
          <button class="btn btn-ghost" type="button" onclick={() => (selectedRaiseOpen = false)}>{S.cancel}</button>
          <button class="btn btn-primary" type="button" onclick={confirmRaise} disabled={app.busy || offline}>
            <Icon name="chip" size={17} /> {S.raiseBtn(fmt(Math.min(maxRaise, Math.max(minRaise, raiseTarget))))}
          </button>
        </div>
      </div>
    </div>
  {/if}
</section>

<style>
  .poker-screen { position: relative; display: flex; flex-direction: column; height: 100dvh; overflow: hidden; background: radial-gradient(ellipse at 50% 20%, #1d211c 0%, #0d100e 55%, #060807 100%); color: var(--cream); isolation: isolate; }
  .poker-stage { --ck: var(--card-ratio, 1); --board-w: clamp(58px, 9.2vh, 90px); --hole-w: clamp(68px, 11vh, 106px); flex: 1; min-height: 0; width: 100%; max-width: 1360px; margin: 0 auto; display: flex; flex-direction: column; gap: 7px; padding: calc(54px + var(--safe-top)) calc(16px + var(--safe-right)) calc(8px + var(--safe-bottom)) calc(16px + var(--safe-left)); }

  .opponents { position: relative; z-index: 45; flex: 0 0 auto; display: flex; flex-wrap: wrap; justify-content: center; align-items: center; gap: 6px; min-height: 46px; padding: 1px 2px 2px; }
  .opponent { position: relative; display: inline-flex; align-items: center; gap: 6px; min-height: 42px; max-width: 250px; padding: 4px 11px 4px 4px; border: 1px solid rgba(244, 223, 189, 0.12); border-radius: 99px; background: rgba(10, 14, 12, 0.68); box-shadow: 0 5px 14px rgba(0, 0, 0, 0.25), inset 0 1px 0 rgba(255, 255, 255, 0.045); backdrop-filter: blur(7px); -webkit-backdrop-filter: blur(7px); transition: border-color 0.2s ease, opacity 0.2s ease, background 0.2s ease; animation: fade-up 0.35s ease both; }
  .opponent.active { border-color: rgba(255, 203, 130, 0.7); background: rgba(28, 25, 18, 0.86); box-shadow: 0 0 0 1px rgba(231, 165, 77, 0.12), 0 0 22px rgba(231, 165, 77, 0.16); }
  .opponent.folded { opacity: 0.45; }
  .opponent.out { opacity: 0.45; }
  .opponent.away { border-style: dashed; opacity: 0.55; }
  .opponent.winner { border-color: rgba(255, 206, 138, 0.72); box-shadow: 0 0 0 1px rgba(231, 165, 77, 0.13), 0 0 24px rgba(231, 165, 77, 0.17); }
  .opp-avatar { flex: 0 0 auto; width: 32px; height: 32px; display: grid; place-items: center; border-radius: 50%; border: 1px solid rgba(244, 223, 189, 0.25); color: #fff1d5; font-family: var(--font-display); font-size: 9.5px; letter-spacing: 0.02em; }
  .opp-copy { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .opp-top { display: flex; align-items: baseline; gap: 5px; min-width: 0; }
  .opp-name { max-width: 112px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: #efe2ce; font-size: 12px; font-weight: 650; line-height: 1.1; }
  .opp-note { color: #aa9b84; font-family: var(--font-label); font-size: 8px; font-weight: 500; letter-spacing: 0.04em; text-transform: uppercase; white-space: nowrap; }
  .opp-bottom { display: flex; align-items: center; gap: 7px; }
  .opp-stack { display: inline-flex; align-items: center; gap: 3px; color: #efc483; font-family: var(--font-label); font-size: 11px; font-weight: 600; line-height: 1; white-space: nowrap; }
  .opp-stack :global(svg) { opacity: 0.76; }
  .opp-cards { display: inline-flex; align-items: center; gap: 3px; color: #a9a08e; font-family: var(--font-label); font-size: 9.5px; font-weight: 500; line-height: 1; white-space: nowrap; }
  .opp-cards :global(svg) { opacity: 0.72; }
  .opp-reveal { display: inline-flex; align-items: center; }
  .opp-reveal-card { display: inline-flex; margin-left: -7px; transform: rotate(calc((var(--i) - 0.5) * 5deg)); filter: drop-shadow(0 2px 3px rgba(0, 0, 0, 0.35)); }
  .opp-reveal-card:first-child { margin-left: 0; }
  .active-dot { position: absolute; right: 7px; top: -3px; width: 8px; height: 8px; border: 2px solid #161c16; border-radius: 50%; background: #ffc873; box-shadow: 0 0 10px rgba(255, 190, 94, 0.8); animation: active-pulse 1.8s ease-in-out infinite; }
  .speech-bubble { position: absolute; z-index: 20; top: calc(100% + 8px); left: 50%; transform: translateX(-50%); width: max-content; max-width: min(250px, 72vw); padding: 7px 10px; border: 1px solid rgba(255, 210, 145, 0.3); border-radius: 11px; background: linear-gradient(160deg, #f2e4ca, #d6c19e); color: #2c2318; font-size: 11.5px; font-weight: 550; line-height: 1.38; text-align: left; box-shadow: 0 9px 20px rgba(0, 0, 0, 0.45); animation: bubble-in 0.28s cubic-bezier(0.2, 0.8, 0.2, 1) both; pointer-events: none; }
  .speech-bubble::before { content: ''; position: absolute; top: -5px; left: 50%; width: 9px; height: 9px; background: #f0e1c8; border-left: 1px solid rgba(255, 210, 145, 0.3); border-top: 1px solid rgba(255, 210, 145, 0.3); transform: translateX(-50%) rotate(45deg); }

  .poker-table-zone { position: relative; flex: 1 1 auto; min-height: 185px; overflow: hidden; border-radius: 23px; background: #1a1c18; box-shadow: 0 20px 46px rgba(0, 0, 0, 0.55), inset 0 0 0 1px rgba(255, 244, 222, 0.11); }
  .table-photo { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; object-position: center 52%; filter: saturate(0.92) contrast(1.02) brightness(0.94); user-select: none; pointer-events: none; }
  .table-veil { position: absolute; inset: 0; pointer-events: none; background: radial-gradient(ellipse at 50% 48%, rgba(5, 8, 6, 0.07) 0%, rgba(5, 8, 6, 0.17) 50%, rgba(3, 6, 4, 0.56) 100%), linear-gradient(180deg, rgba(4, 7, 5, 0.28) 0%, transparent 20%, transparent 74%, rgba(4, 7, 5, 0.46) 100%); }
  .poker-table-zone::after { content: ''; position: absolute; inset: 0; pointer-events: none; border-radius: inherit; box-shadow: inset 0 0 46px rgba(0, 0, 0, 0.38), inset 0 1px 0 rgba(255, 243, 217, 0.12); }
  .pot-badge { position: absolute; z-index: 3; top: 12px; left: 50%; transform: translateX(-50%); display: inline-flex; align-items: baseline; gap: 7px; padding: 4px 14px 5px; border: 1px solid rgba(255, 226, 181, 0.19); border-radius: 99px; background: rgba(6, 10, 8, 0.5); backdrop-filter: blur(6px); -webkit-backdrop-filter: blur(6px); white-space: nowrap; box-shadow: 0 5px 14px rgba(0, 0, 0, 0.24); }
  .pot-badge span { color: #d8b684; font-family: var(--font-label); font-size: 9.5px; font-weight: 600; letter-spacing: 0.15em; text-transform: uppercase; }
  .pot-badge strong { color: #ffe1aa; font-family: var(--font-display); font-size: clamp(20px, 2.3vw, 28px); font-weight: 400; line-height: 1; text-shadow: 0 0 20px rgba(231, 165, 77, 0.2); }
  .board-area { position: absolute; inset: 0; z-index: 2; display: flex; align-items: center; justify-content: center; padding: 44px 72px 14px; }
  .board-row { display: flex; align-items: center; justify-content: center; gap: clamp(4px, 0.85vw, 11px); }
  .board-card { width: calc(var(--board-w) * var(--ck)); height: calc(var(--board-w) * var(--ck) * 1.42); filter: drop-shadow(0 9px 9px rgba(0, 0, 0, 0.34)); animation: card-in 0.36s cubic-bezier(0.2, 0.8, 0.2, 1) both; animation-delay: calc(var(--i, 0) * 45ms); }
  .board-card :global(.playing-card) { --cw: var(--board-w); animation: none; width: 100%; height: 100%; }
  .board-slot { display: block; width: calc(var(--board-w) * var(--ck)); height: calc(var(--board-w) * var(--ck) * 1.42); border: 1px dashed rgba(245, 225, 191, 0.25); border-radius: calc(var(--board-w) * var(--ck) * 0.095); background: rgba(5, 9, 7, 0.18); box-shadow: inset 0 0 14px rgba(0, 0, 0, 0.15); }
  .poker-dock { flex: 0 0 auto; display: flex; flex-direction: column; gap: 5px; min-height: 0; }
  .poker-actions { display: flex; align-items: center; justify-content: center; gap: 8px; min-height: 47px; }
  .pa-btn { min-height: 44px; height: 44px; padding: 0 25px; border-radius: 99px; font-size: 13px; letter-spacing: 0.065em; gap: 6px; }
  .pa-fold { color: #c0b4a2; border-color: rgba(244, 223, 189, 0.13); background: rgba(10, 14, 12, 0.42); box-shadow: none; backdrop-filter: none; -webkit-backdrop-filter: none; padding: 0 18px; }
  .pa-fold:hover:not(:disabled) { color: #ffc6b9; border-color: rgba(222, 102, 90, 0.3); background: rgba(85, 32, 27, 0.48); }
  .pa-raise { min-width: 112px; }
  .wait-line { display: flex; align-items: center; justify-content: center; gap: 7px; min-height: 38px; padding: 2px 10px; color: #d1c6b4; font-size: 11.5px; font-weight: 500; line-height: 1.3; text-align: center; text-shadow: 0 1px 8px rgba(0, 0, 0, 0.8); }
  .thinking-dots { display: inline-flex; align-items: center; gap: 3px; }
  .thinking-dots i { width: 4px; height: 4px; border-radius: 50%; background: currentColor; animation: dot-bounce 1.25s ease-in-out infinite; opacity: 0.55; }
  .thinking-dots i:nth-child(2) { animation-delay: 0.16s; }
  .thinking-dots i:nth-child(3) { animation-delay: 0.32s; }
  .hand-over-bar { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 8px 10px 8px 13px; border: 1px solid rgba(231, 165, 77, 0.25); border-radius: 12px; background: linear-gradient(125deg, rgba(231, 165, 77, 0.09), transparent 46%), rgba(12, 17, 13, 0.82); box-shadow: 0 10px 26px rgba(0, 0, 0, 0.25), inset 0 1px 0 rgba(255, 255, 255, 0.045); backdrop-filter: blur(8px); -webkit-backdrop-filter: blur(8px); }
  .hand-over-copy { min-width: 0; flex: 1; }
  .hand-over-kicker { display: inline-flex; align-items: center; gap: 5px; color: var(--amber-light); font-family: var(--font-label); font-size: 10px; font-weight: 600; letter-spacing: 0.09em; text-transform: uppercase; line-height: 1.2; }
  .hand-over-copy p { max-height: 36px; overflow-y: auto; margin-top: 3px; color: #c8bfae; font-size: 11px; line-height: 1.42; padding-right: 4px; }
  .hand-over-actions { flex: 0 0 auto; display: flex; align-items: center; gap: 5px; }
  .hand-over-actions .btn { min-height: 37px; font-size: 10.5px; padding: 0 11px; letter-spacing: 0.045em; border-radius: 99px; }
  .hand-over-wait { flex: 0 0 auto; display: inline-flex; align-items: center; gap: 6px; color: #b7ae9d; font-size: 10.5px; white-space: nowrap; }
  .hand-over-wait .spinner { width: 13px; height: 13px; }

  .poker-hole-row { display: flex; align-items: flex-end; justify-content: center; gap: clamp(12px, 2.2vw, 26px); min-height: calc(var(--hole-w) * var(--ck) * 1.42 + 8px); padding-top: 2px; }
  .my-hole-cards { display: flex; align-items: flex-end; gap: 9px; padding-top: 4px; transition: opacity 0.2s ease, filter 0.2s ease; }
  .my-hole-cards :global(.playing-card) { --cw: var(--hole-w); }
  .my-hole-cards.folded { opacity: 0.42; filter: saturate(0.45); }
  .my-hole-cards.my-turn :global(.playing-card) { box-shadow: 0 0 0 1.5px rgba(255, 210, 142, 0.55), 0 0 22px rgba(231, 165, 77, 0.18), 0 10px 20px rgba(0, 0, 0, 0.38); }
  .my-hole-cards.winning :global(.playing-card) { box-shadow: 0 0 0 1.5px rgba(255, 210, 142, 0.85), 0 0 28px rgba(231, 165, 77, 0.24), 0 10px 20px rgba(0, 0, 0, 0.4); }
  .hole-empty { display: flex; align-items: center; gap: 10px; width: calc(var(--hole-w) * var(--ck) * 2.15); height: calc(var(--hole-w) * var(--ck) * 1.42); padding: 10px 14px; border: 1px dashed rgba(244, 223, 189, 0.22); border-radius: 12px; background: rgba(7, 11, 9, 0.28); color: #c2b5a0; }
  .hole-empty span { font-family: Georgia, 'Times New Roman', serif; font-size: 39px; line-height: 1; color: rgba(231, 165, 77, 0.45); }
  .hole-empty small { max-width: 110px; font-family: var(--font-label); font-size: 10px; font-weight: 500; letter-spacing: 0.06em; text-transform: uppercase; line-height: 1.4; }
  .my-stack { display: flex; flex-direction: column; align-items: flex-start; gap: 2px; min-width: 96px; padding: 5px 9px 6px; border: 1px solid rgba(244, 223, 189, 0.1); border-radius: 11px; background: rgba(6, 10, 8, 0.42); backdrop-filter: blur(5px); -webkit-backdrop-filter: blur(5px); }
  .stack-caption { color: #9f9686; font-family: var(--font-label); font-size: 8px; font-weight: 500; letter-spacing: 0.13em; text-transform: uppercase; line-height: 1.2; }
  .my-stack strong { display: inline-flex; align-items: center; gap: 5px; color: #f4d092; font-family: var(--font-label); font-size: 18px; font-weight: 600; letter-spacing: 0.015em; line-height: 1.1; }
  .my-stack strong :global(svg) { color: #e0a657; opacity: 0.85; }
  .stack-sub { color: #a39a88; font-size: 9px; line-height: 1.35; white-space: nowrap; }
  .my-stack.stack-empty strong { color: #b4a68f; }

  .result-overlay { position: absolute; inset: 0; z-index: 60; display: flex; align-items: center; justify-content: center; padding: 16px; background: rgba(2, 5, 4, 0.72); backdrop-filter: blur(9px); -webkit-backdrop-filter: blur(9px); animation: fade-in 0.22s ease both; }
  .result-card { width: min(430px, 100%); max-height: 100%; overflow-y: auto; padding: 25px 25px 19px; display: flex; flex-direction: column; align-items: center; text-align: center; border: 1px solid rgba(244, 223, 189, 0.2); border-radius: 22px; background: radial-gradient(ellipse at 50% 0%, rgba(231, 165, 77, 0.14), transparent 48%), linear-gradient(160deg, #1d241e, #0f1411 78%); box-shadow: 0 30px 90px rgba(0, 0, 0, 0.7), inset 0 1px 0 rgba(255, 255, 255, 0.07); animation: modal-in 0.32s cubic-bezier(0.2, 0.8, 0.2, 1) both; scrollbar-width: thin; }
  .result-emblem { display: grid; place-items: center; width: 74px; height: 74px; margin-bottom: 14px; border: 1px solid rgba(244, 211, 154, 0.46); border-radius: 50%; background: radial-gradient(circle at 36% 28%, #8e683c, #3b2b1a 72%); color: #ffe0ac; box-shadow: inset 0 2px 5px rgba(255, 255, 255, 0.14), 0 8px 24px rgba(0, 0, 0, 0.4); }
  .result-card.lose .result-emblem { border-color: rgba(158, 182, 170, 0.35); background: radial-gradient(circle at 36% 28%, #3f5c4e, #1d3027 72%); color: #c5d8cc; }
  .result-card .eyebrow { margin-bottom: 6px; }
  .result-card h2 { font-family: var(--font-display); font-size: clamp(27px, 4vw, 35px); font-weight: 400; line-height: 1.08; color: #f9ecda; }
  .result-card p { max-width: 330px; margin-top: 9px; color: #b8ae9d; font-size: 13px; line-height: 1.58; }
  .reward-box { width: 100%; margin-top: 11px; padding: 8px 10px; border: 1px solid rgba(244, 223, 189, 0.11); border-radius: 11px; background: rgba(5, 9, 7, 0.32); display: flex; flex-direction: column; gap: 5px; }
  .reward-main { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; color: #b5ab98; font-family: var(--font-label); font-size: 9.5px; font-weight: 500; letter-spacing: 0.06em; text-transform: uppercase; }
  .reward-main strong { color: #ffd28e; font-family: var(--font-label); font-size: 16px; font-weight: 600; letter-spacing: 0.01em; white-space: nowrap; }
  .reward-main.lost { justify-content: center; color: #8e8779; }
  .unlock-list { display: flex; flex-direction: column; gap: 3px; border-top: 1px solid rgba(244, 223, 189, 0.08); padding-top: 5px; }
  .unlock-row { display: flex; justify-content: space-between; gap: 8px; color: #c8bca8; font-size: 10px; line-height: 1.35; text-align: left; }
  .unlock-row b { color: #f2d39c; font-weight: 600; }
  .unlock-row em { color: #e4bd80; font-family: var(--font-label); font-size: 9.5px; font-style: normal; white-space: nowrap; }
  .result-stats { display: flex; align-items: center; gap: 10px; margin-top: 12px; color: #918b7e; font-family: var(--font-label); font-size: 9.5px; font-weight: 500; letter-spacing: 0.06em; text-transform: uppercase; }
  .result-stats b { color: #f0c787; font-size: 13px; font-weight: 600; margin-right: 2px; }
  .result-stats i { width: 3px; height: 3px; border-radius: 50%; background: #796f5c; }
  .result-primary { margin-top: 18px; min-height: 52px; }
  .result-hint { margin-top: 8px; color: #777164; font-size: 10.5px; line-height: 1.4; }
  .result-wait { display: flex; align-items: center; justify-content: center; gap: 8px; margin-top: 20px; padding: 10px 12px; border: 1px solid var(--line); border-radius: 10px; color: #c9bda8; font-size: 11.5px; line-height: 1.4; }
  .result-wait .spinner { width: 15px; height: 15px; }
  .result-exit { margin-top: 9px; color: #9e9687; font-size: 11px; }

  .raise-overlay { align-items: center; z-index: 100; }
  .raise-sheet { width: min(500px, 100%); padding-bottom: 22px; }
  .raise-summary { display: grid; grid-template-columns: repeat(3, 1fr); gap: 7px; }
  .raise-summary div { display: flex; flex-direction: column; gap: 3px; padding: 9px 10px; border: 1px solid rgba(244, 223, 189, 0.09); border-radius: 9px; background: rgba(5, 9, 7, 0.32); }
  .raise-summary span { color: var(--faint); font-family: var(--font-label); font-size: 9px; font-weight: 500; letter-spacing: 0.1em; text-transform: uppercase; }
  .raise-summary b { color: #f0d19f; font-family: var(--font-label); font-size: 17px; font-weight: 600; line-height: 1.15; white-space: nowrap; }
  .raise-target-display { display: flex; align-items: baseline; justify-content: center; gap: 7px; margin: 19px 0 5px; }
  .raise-target-display span { color: #b2a896; font-family: var(--font-label); font-size: 12.5px; font-weight: 500; letter-spacing: 0.08em; text-transform: uppercase; }
  .raise-target-display strong { color: #ffd896; font-family: var(--font-display); font-size: 38px; font-weight: 400; line-height: 1; text-shadow: 0 0 24px rgba(231, 165, 77, 0.25); }
  .raise-target-display small { color: #898375; font-size: 10px; }
  .raise-slider { --fill: 50%; -webkit-appearance: none; appearance: none; display: block; width: 100%; height: 27px; margin: 9px 0 0; background: transparent; cursor: pointer; }
  .raise-slider::-webkit-slider-runnable-track { height: 5px; border-radius: 99px; background: linear-gradient(90deg, var(--amber) 0%, var(--amber) var(--fill), rgba(244, 223, 189, 0.16) var(--fill), rgba(244, 223, 189, 0.16) 100%); }
  .raise-slider::-webkit-slider-thumb { -webkit-appearance: none; appearance: none; width: 21px; height: 21px; margin-top: -8px; border: 2px solid #24180c; border-radius: 50%; background: radial-gradient(circle at 35% 30%, #fff1d1, #e9a950 72%); box-shadow: 0 2px 8px rgba(0, 0, 0, 0.5), 0 0 0 3px rgba(231, 165, 77, 0.18); }
  .raise-slider::-moz-range-track { height: 5px; border-radius: 99px; background: rgba(244, 223, 189, 0.16); }
  .raise-slider::-moz-range-progress { height: 5px; border-radius: 99px; background: var(--amber); }
  .raise-slider::-moz-range-thumb { width: 19px; height: 19px; border: 2px solid #24180c; border-radius: 50%; background: #e9a950; }
  .raise-bounds { display: flex; justify-content: space-between; color: var(--faint); font-family: var(--font-label); font-size: 9.5px; font-weight: 500; letter-spacing: 0.035em; line-height: 1.2; }
  .raise-quick { display: grid; grid-template-columns: repeat(3, 1fr); gap: 7px; margin-top: 14px; }
  .raise-quick button { display: flex; flex-direction: column; align-items: center; gap: 2px; min-width: 0; padding: 8px 5px 7px; border: 1px solid rgba(244, 223, 189, 0.12); border-radius: 9px; background: rgba(5, 9, 7, 0.35); color: #d4c5ae; font-family: var(--font-label); transition: border-color 0.16s ease, background 0.16s ease, color 0.16s ease; }
  .raise-quick button:hover { border-color: rgba(255, 208, 140, 0.4); background: rgba(231, 165, 77, 0.08); }
  .raise-quick button.active { border-color: rgba(255, 203, 130, 0.6); background: rgba(85, 59, 27, 0.5); color: #ffd696; }
  .raise-quick b { font-size: 12.5px; font-weight: 600; letter-spacing: 0.025em; line-height: 1.2; white-space: nowrap; }
  .raise-quick small { color: #948d7e; font-family: var(--font-body); font-size: 10px; font-weight: 500; line-height: 1.2; white-space: nowrap; }
  .raise-actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 17px; }
  .raise-actions .btn-primary { flex: 1 1 auto; min-width: 0; padding: 0 14px; font-size: 12.5px; }

  @keyframes active-pulse { 0%, 100% { transform: scale(0.9); opacity: 0.7; } 50% { transform: scale(1.15); opacity: 1; } }
  @keyframes bubble-in { from { opacity: 0; transform: translate(-50%, -5px) scale(0.92); } to { opacity: 1; transform: translate(-50%, 0) scale(1); } }
  @keyframes dot-bounce { 0%, 60%, 100% { transform: translateY(0); opacity: 0.35; } 30% { transform: translateY(-3px); opacity: 1; } }

  @media (max-width: 900px) {
    .poker-stage { --board-w: clamp(54px, 8vh, 72px); --hole-w: clamp(62px, 9.4vh, 86px); padding-left: 10px; padding-right: 10px; }
    .board-area { padding-left: 20px; padding-right: 20px; }
    .opp-name { font-size: 11px; }
  }
  @media (max-width: 640px) {
    .poker-stage { --board-w: clamp(47px, 7.3dvh, 60px); --hole-w: clamp(62px, 16vw, 78px); gap: 4px; padding: calc(48px + var(--safe-top)) calc(7px + var(--safe-right)) calc(4px + var(--safe-bottom)) calc(7px + var(--safe-left)); }
    .opponents { gap: 4px; min-height: 38px; justify-content: flex-start; }
    .opponent { min-height: 35px; padding: 3px 8px 3px 3px; gap: 4px; max-width: 210px; }
    .opp-avatar { width: 26px; height: 26px; font-size: 8px; }
    .opp-name { max-width: 78px; font-size: 10.5px; }
    .opp-note { display: none; }
    .opp-stack { font-size: 9.5px; gap: 2px; }
    .opp-stack :global(svg) { width: 10px; height: 10px; }
    .opp-cards { font-size: 8.5px; }
    .active-dot { width: 7px; height: 7px; right: 4px; top: -2px; }
    .speech-bubble { font-size: 10.5px; padding: 6px 8px; max-width: 68vw; }
    .poker-table-zone { border-radius: 18px; min-height: 155px; }
    .pot-badge { top: 8px; padding: 3px 10px 4px; gap: 5px; }
    .pot-badge span { font-size: 8px; letter-spacing: 0.1em; }
    .pot-badge strong { font-size: 22px; }
    .board-area { padding: 33px 7px 6px; }
    .board-row { gap: clamp(3px, 1vw, 5px); }
    .poker-dock { gap: 3px; }
    .poker-actions { min-height: 44px; gap: 5px; }
    .pa-btn { flex: 1 1 0; min-width: 0; min-height: 41px; height: 41px; padding: 0 9px; font-size: 11.5px; gap: 4px; letter-spacing: 0.025em; }
    .pa-fold { flex: 0.82 1 0; padding: 0 8px; }
    .pa-raise { min-width: 0; flex: 1.15 1 0; }
    .wait-line { min-height: 35px; font-size: 10.5px; padding: 2px 6px; }
    .hand-over-bar { flex-direction: column; align-items: stretch; gap: 6px; padding: 8px 9px; }
    .hand-over-copy p { max-height: 32px; font-size: 10.5px; }
    .hand-over-kicker { font-size: 8.5px; }
    .hand-over-actions { justify-content: stretch; }
    .hand-over-actions .btn { flex: 1; min-height: 37px; font-size: 10px; padding: 0 8px; }
    .hand-over-wait { justify-content: center; font-size: 10px; padding: 2px 0; }
    .poker-hole-row { gap: 11px; }
    .my-hole-cards { gap: 6px; padding-top: 2px; }
    .my-stack { min-width: 86px; padding: 4px 8px 5px; }
    .stack-caption { font-size: 7px; }
    .my-stack strong { font-size: 15px; gap: 4px; }
    .my-stack strong :global(svg) { width: 13px; height: 13px; }
    .stack-sub { font-size: 8px; max-width: 92px; overflow: hidden; text-overflow: ellipsis; }
    .hole-empty { padding: 7px 9px; gap: 7px; }
    .hole-empty span { font-size: 30px; }
    .hole-empty small { font-size: 8.5px; max-width: 86px; }
    .result-card { padding: 22px 17px 16px; border-radius: 19px; }
    .result-emblem { width: 62px; height: 62px; margin-bottom: 11px; }
    .result-emblem :global(svg) { width: 29px; height: 29px; }
    .result-card h2 { font-size: 26px; }
    .result-card p { font-size: 12px; }
    .reward-box { margin-top: 8px; padding: 7px 8px; }
    .reward-main { font-size: 8.5px; }
    .reward-main strong { font-size: 14px; }
    .result-primary { min-height: 50px; margin-top: 16px; }
    .raise-overlay { align-items: flex-end; padding: 8px; }
    .raise-sheet { width: 100%; padding: 20px 16px calc(15px + var(--safe-bottom)); border-radius: 20px; }
    .raise-summary div { padding: 8px 8px; }
    .raise-summary b { font-size: 15px; }
    .raise-target-display { margin-top: 14px; }
    .raise-target-display strong { font-size: 34px; }
    .raise-target-display small { display: none; }
    .raise-actions { flex-direction: column-reverse; margin-top: 12px; }
    .raise-actions .btn { width: 100%; min-height: 45px; }
  }
  @media (max-height: 650px) and (min-width: 641px) {
    .poker-stage { --board-w: clamp(48px, 9vh, 64px); --hole-w: clamp(58px, 14vh, 76px); gap: 2px; padding-top: calc(46px + var(--safe-top)); padding-bottom: 3px; }
    .opponent { min-height: 35px; padding: 3px 8px 3px 3px; }
    .opp-avatar { width: 27px; height: 27px; font-size: 8.5px; }
    .opp-name { font-size: 11px; }
    .poker-table-zone { min-height: 135px; }
    .board-area { padding-top: 38px; padding-bottom: 8px; }
    .pot-badge { top: 7px; padding: 3px 11px 4px; }
    .pot-badge strong { font-size: 21px; }
    .poker-actions { min-height: 37px; }
    .pa-btn { min-height: 35px; height: 35px; font-size: 11.5px; padding: 0 19px; }
    .wait-line { min-height: 32px; font-size: 10px; }
    .hand-over-bar { padding: 5px 8px; }
    .hand-over-copy p { max-height: 28px; font-size: 10px; }
    .hand-over-actions .btn { min-height: 32px; }
    .poker-dock { gap: 2px; }
    .my-stack { padding: 3px 8px 4px; }
  }
  @media (max-height: 680px) and (max-width: 640px) {
    .poker-stage { --board-w: clamp(42px, 6.4dvh, 52px); --hole-w: clamp(54px, 13.5vw, 64px); }
    .poker-table-zone { min-height: 122px; }
    .board-area { padding-top: 27px; padding-bottom: 4px; }
    .opponents { min-height: 34px; }
    .poker-actions { min-height: 38px; }
    .pa-btn { min-height: 36px; height: 36px; font-size: 10.5px; }
    .wait-line { min-height: 31px; }
  }
</style>
