<script lang="ts">
  import BrandMark from './BrandMark.svelte';
  import Icon from './Icon.svelte';
  import { app, type NetTab } from '../state.svelte';
  import { normalizeAddress } from '../api';
  import type { GameMode, RoomConfig } from '../types';
  import { playSound } from '../sound';

  const ru = {
    back: 'Назад', soundOn: 'Выключить звук', soundOff: 'Включить звук',
    eyebrow: 'Собираемся за столом',
    headings: { bots: 'Выбирай игру', host: 'Открывай стол', join: 'Заходи в подъезд' },
    subs: {
      bots: 'Выбери игру и правила. Ботов добавим в лобби — там же можно позвать друзей по сети.',
      host: 'Ты — хозяин стола. Настрой игру, открой стол и дай друзьям адрес из лобби.',
      join: 'Введи адрес, который показывает хозяин стола. Один Wi-Fi или точка доступа — и вы за одним столом.',
    },
    tabs: { bots: 'С ботами', host: 'Создать стол', join: 'Подключиться' }, tabsAria: 'Режим игры',
    joinKicker: 'Сеть без интернета', joinTitle: 'Один Wi-Fi — один стол',
    guide: [
      ['Хозяин открывает стол', 'На своём устройстве нажимает «По сети» → «Создать стол».'],
      ['Вы на том же Wi-Fi или точке доступа', 'Можно раздать интернет с телефона — главное, чтобы все были в одной сети.'],
      ['Вводишь адрес с его экрана', 'Например, 192.168.1.25:47321 — и ты уже в лобби.'],
    ],
    guideNote: 'Интернет и аккаунты не нужны. Если Windows спросит доступ к сети для хозяина — разреши.',
    games: 'Игра', gamesHint: 'можно сменить до раздачи', gameChoiceAria: 'Выбор игры',
    solitaireTitle: 'Пасьянс «Паук»', solitaireDesc: 'Классическая косынка на 104 карты. Один игрок, без сети и ботов.', solitaireSolo: 'Одиночная игра', solitaireCta: 'Играть', solitaireAria: 'Открыть пасьянс «Паук»',
    durakTitle: 'Дурак', durakDesc: 'Подкидной, переводной, с козырем. Джокер на фарт бьёт любую карту.', players: '2–6 игроков', deckMeta: '24 / 36 / 52',
    pokerTitle: 'Техасский холдем', pokerDesc: 'Безлимитный холдем: две карты, пять в центре, банк и характер.', pokerMeta: 'флеши и блефы',
    joinIntroTitle: 'Адрес стола', joinIntro: 'Хозяин видит его в лобби. Цифры и порт — как на экране, без пробелов.',
    address: 'Адрес', name: 'Твой позывной', namePlaceholder: 'Бродяга', joinHint: 'Обычно адрес выглядит как 192.168.… или 10.…:47321', hostBadge: 'хозяин стола',
    deck: 'Колода', deckAria: 'Размер колоды', deckHints: { 24: 'дворовая', 36: 'классика', 52: 'полная' },
    transfer: 'Переводной', transferHint: 'Можно переводить ход картой того же достоинства', transferAria: 'Переводной режим',
    stackSpec: 'Стартовый стек', chips: 'фишек', blindsSpec: 'Блайнды', growth: 'растут каждые 8 раздач', format: 'Формат', noLimit: 'безлимитный холдем',
    maxPlayers: 'Максимум игроков', maxPlayersHint: 'ты + боты + гости',
    luck: 'Фарт', luckDurak: 'Шанс поймать Джокера при раздаче. Для тебя и для ботов.', luckPoker: 'Шанс улучшить худшую карту в закрытую. Для тебя и для ботов.', luckAria: 'Шанс фарта в процентах', luckScale: ['без чудес', 'как в жизни', 'дикий фарт'],
    summaryJoin: 'Подключение по локальной сети', holdem: 'холдем', stackShort: 'стек 1 000', transferShort: 'переводной', noTransferShort: 'без перевода',
    cardsShort: (v: number) => `${v} карт`, upTo: (v: number) => `до ${v} игроков`,
    cta: { bots: 'Собрать стол', host: 'Открыть стол', join: 'Подключиться' }, busy: 'Секунду…',
    footHost: 'Откроешь стол — покажем адрес для друзей. Нужен один Wi-Fi на всех.', footBots: 'Ботов и соперников добавишь в лобби. Можно добавить друзей по сети и позже.', footJoin: 'Без регистрации. Всё происходит только между вашими устройствами.',
    badAddress: 'Адрес непонятный. Пример: 192.168.1.25:47321',
  };
  const en = {
    back: 'Back', soundOn: 'Turn sound off', soundOff: 'Turn sound on',
    eyebrow: 'Gathering at the table',
    headings: { bots: 'Pick your game', host: 'Open a table', join: 'Step into the stairwell' },
    subs: {
      bots: 'Pick a game and its rules. We’ll add bots in the lobby — you can invite friends over the network there too.',
      host: 'You are the host. Set up the game, open the table and share the address from the lobby.',
      join: 'Enter the address shown on the host’s screen. One Wi‑Fi or hotspot — and you share the same table.',
    },
    tabs: { bots: 'With bots', host: 'Host a table', join: 'Join a table' }, tabsAria: 'Play mode',
    joinKicker: 'Network without internet', joinTitle: 'One Wi‑Fi — one table',
    guide: [
      ['The host opens a table', 'On their device: “Play by network” → “Host a table”.'],
      ['Everyone on the same Wi‑Fi or hotspot', 'A phone can share its hotspot — just make sure everyone is on the same network.'],
      ['Enter the address from their screen', 'For example, 192.168.1.25:47321 — and you are in the lobby.'],
    ],
    guideNote: 'No internet or accounts needed. If Windows asks for network access on the host device — allow it.',
    games: 'Game', gamesHint: 'you can change it before the deal', gameChoiceAria: 'Game choice',
    solitaireTitle: 'Spider Solitaire', solitaireDesc: 'Classic 104-card patience. One player, no network or bots.', solitaireSolo: 'Solo game', solitaireCta: 'Play', solitaireAria: 'Open Spider Solitaire',
    durakTitle: 'Durak', durakDesc: 'Attack, defend, pass on — with trumps. A lucky Joker beats any card.', players: '2–6 players', deckMeta: '24 / 36 / 52',
    pokerTitle: 'Texas Hold’em', pokerDesc: 'No-limit Hold’em: two cards, five in the middle, a pot and a bit of nerve.', pokerMeta: 'flushes & bluffs',
    joinIntroTitle: 'Table address', joinIntro: 'The host sees it in the lobby. Type the digits and port exactly as shown, without spaces.',
    address: 'Address', name: 'Your nickname', namePlaceholder: 'Brod', joinHint: 'Usually it looks like 192.168.… or 10.…:47321', hostBadge: 'table host',
    deck: 'Deck', deckAria: 'Deck size', deckHints: { 24: 'yard classic', 36: 'classic', 52: 'full' },
    transfer: 'Passing on', transferHint: 'You can pass the attack on with a card of the same rank', transferAria: 'Passing on',
    stackSpec: 'Starting stack', chips: 'chips', blindsSpec: 'Blinds', growth: 'rise every 8 hands', format: 'Format', noLimit: 'no-limit Hold’em',
    maxPlayers: 'Max players', maxPlayersHint: 'you + bots + guests',
    luck: 'Luck', luckDurak: 'A chance to catch a Joker in the deal. For you and for bots alike.', luckPoker: 'A chance to improve your weakest hole card unseen. For you and for bots alike.', luckAria: 'Luck chance, percent', luckScale: ['no miracles', 'real life', 'wild luck'],
    summaryJoin: 'Local network connection', holdem: 'Hold’em', stackShort: 'stack 1,000', transferShort: 'passing on', noTransferShort: 'no passing on',
    cardsShort: (v: number) => `${v} cards`, upTo: (v: number) => `up to ${v} players`,
    cta: { bots: 'Set the table', host: 'Open the table', join: 'Join the table' }, busy: 'One moment…',
    footHost: 'Once opened, we’ll show the address for friends. Everyone needs the same Wi‑Fi.', footBots: 'Add bots and rivals in the lobby. You can invite friends over the network too.', footJoin: 'No sign-up. Everything stays between your devices.',
    badAddress: 'That address does not look right. Example: 192.168.1.25:47321',
  };
  const S = $derived(app.language === 'ru' ? ru : en);

  let mode = $state<GameMode>(app.pickerMode);
  let netTab = $state<NetTab>(app.netTab);
  let playerName = $state(app.playerName);
  let address = $state('');
  let deckSize = $state<24 | 36 | 52>(36);
  let transferable = $state(true);
  let maxPlayers = $state(4);
  let luckPercent = $state(7);

  const deckOptions = $derived(([24, 36, 52] as (24 | 36 | 52)[]).map((value) => ({
    value, label: String(value), hint: S.deckHints[value],
  })));
  const playerOptions = [2, 3, 4, 5, 6];
  const tabs = $derived<{ id: NetTab; label: string; icon: string }[]>([
    { id: 'bots', label: S.tabs.bots, icon: 'cards' },
    { id: 'host', label: S.tabs.host, icon: 'wifi' },
    { id: 'join', label: S.tabs.join, icon: 'users' },
  ]);
  const heading = $derived(S.headings[netTab]);
  const subheading = $derived(S.subs[netTab]);
  const ctaLabel = $derived(S.cta[netTab]);
  const ctaIcon = $derived(netTab === 'host' ? 'wifi' : netTab === 'join' ? 'arrow-right' : 'cards');

  function pickTab(tab: NetTab) {
    if (app.busy) return;
    netTab = tab;
    app.netTab = tab;
    playSound('click');
  }
  function pickMode(next: GameMode) {
    if (app.busy) return;
    mode = next;
    app.pickerMode = next;
    playSound('select');
  }
  function buildConfig(): RoomConfig {
    if (mode === 'durak') {
      return { luckPercent, durakRules: { deckSize, maxPlayers, transferable, allowDraw: true }, pokerRules: null };
    }
    return { luckPercent, durakRules: null, pokerRules: { startingStack: 1000, smallBlind: 10, maxPlayers, blindIncreaseEvery: 8 } };
  }
  async function submit(event?: SubmitEvent) {
    event?.preventDefault();
    if (app.busy) return;
    app.saveName(playerName);
    if (netTab === 'join') {
      if (!normalizeAddress(address)) {
        app.showToast(S.badAddress, 'error');
        return;
      }
      await app.joinLan(address, playerName);
      return;
    }
    const config = buildConfig();
    if (netTab === 'host') await app.createLanHost(mode, config);
    else await app.createOffline(mode, config);
  }
</script>

<section class="picker-screen">
  <div class="picker-atmosphere" aria-hidden="true"></div>
  <header class="sub-top">
    <button class="btn btn-ghost btn-sm back-btn" type="button" onclick={() => app.backToMenu()} disabled={app.busy}>
      <Icon name="arrow-left" size={18} /><span>{S.back}</span>
    </button>
    <div class="sub-brand"><BrandMark compact /></div>
    <button class="btn btn-icon btn-ghost sub-sound" type="button" onclick={() => app.toggleSound()} aria-label={app.soundOn ? S.soundOn : S.soundOff}>
      <Icon name={app.soundOn ? 'volume' : 'volume-off'} size={19} />
    </button>
  </header>

  <main class="picker-main">
    <div class="picker-heading">
      <div class="eyebrow">{S.eyebrow}</div>
      <h1>{heading}</h1>
      <p>{subheading}</p>
    </div>

    <div class="picker-layout" class:join-layout={netTab === 'join'}>
      <div class="picker-left">
        {#if netTab === 'join'}
          <section class="join-guide glass-panel">
            <div class="guide-head">
              <span class="guide-art" aria-hidden="true">
                <span class="signal-ring r1"></span><span class="signal-ring r2"></span><span class="signal-ring r3"></span>
                <Icon name="wifi" size={38} />
              </span>
              <div><div class="eyebrow no-line">{S.joinKicker}</div><h2>{S.joinTitle}</h2></div>
            </div>
            <ol class="guide-steps">
              {#each S.guide as step, index}
                <li><b>{index + 1}</b><div><strong>{step[0]}</strong><span>{step[1]}</span></div></li>
              {/each}
            </ol>
            <p class="guide-note"><Icon name="info" size={16} /> {S.guideNote}</p>
          </section>
        {:else}
          <div class="games-label"><span>{S.games}</span><span class="games-hint">{S.gamesHint}</span></div>
          <div class="game-choice" role="group" aria-label={S.gameChoiceAria}>
            <button class="game-tile durak" class:active={mode === 'durak'} type="button" onclick={() => pickMode('durak')} aria-pressed={mode === 'durak'} disabled={app.busy}>
              <div class="tile-art" aria-hidden="true">
                <span class="art-glow"></span>
                <span class="fan-card fc1"><b>6</b><i>♥</i></span><span class="fan-card fc2"><b>J</b><i>♠</i></span><span class="fan-card fc3"><b>A</b><i>♦</i></span>
              </div>
              <div class="tile-copy">
                <span class="tile-index">01</span><h2>{S.durakTitle}</h2><p>{S.durakDesc}</p>
                <div class="tile-meta"><span><Icon name="users" size={14} /> {S.players}</span><span><Icon name="deck" size={14} /> {S.deckMeta}</span></div>
              </div>
              <span class="tile-check" class:on={mode === 'durak'}>{#if mode === 'durak'}<Icon name="check" size={16} />{/if}</span>
            </button>
            <button class="game-tile poker" class:active={mode === 'poker'} type="button" onclick={() => pickMode('poker')} aria-pressed={mode === 'poker'} disabled={app.busy}>
              <div class="tile-art" aria-hidden="true">
                <span class="art-glow"></span>
                <span class="fan-card fc1"><b>A</b><i>♠</i></span><span class="fan-card fc2"><b>K</b><i>♠</i></span>
                <span class="poker-chip c1">25</span><span class="poker-chip c2">100</span>
              </div>
              <div class="tile-copy">
                <span class="tile-index">02</span><h2>{S.pokerTitle}</h2><p>{S.pokerDesc}</p>
                <div class="tile-meta"><span><Icon name="users" size={14} /> {S.players}</span><span><Icon name="sparkles" size={14} /> {S.pokerMeta}</span></div>
              </div>
              <span class="tile-check" class:on={mode === 'poker'}>{#if mode === 'poker'}<Icon name="check" size={16} />{/if}</span>
            </button>
          </div>
          {#if netTab === 'bots'}
            <button class="solitaire-teaser" type="button" onclick={() => app.openSolitaire()} aria-label={S.solitaireAria}>
              <span class="teaser-spider" aria-hidden="true"><Icon name="spider" size={30} /></span>
              <span class="teaser-copy">
                <small>03 · {S.solitaireSolo}</small>
                <strong>{S.solitaireTitle}</strong>
                <span>{S.solitaireDesc}</span>
              </span>
              <span class="teaser-go">{S.solitaireCta} <Icon name="arrow-right" size={16} /></span>
            </button>
          {/if}
        {/if}
      </div>

      <form class="setup-card glass-panel" onsubmit={submit} novalidate>
        <div class="net-tabs" role="tablist" aria-label={S.tabsAria}>
          {#each tabs as tab}
            <button class="net-tab" class:active={netTab === tab.id} type="button" role="tab" aria-selected={netTab === tab.id} onclick={() => pickTab(tab.id)} disabled={app.busy}>
              <Icon name={tab.icon} size={17} /><span>{tab.label}</span>
            </button>
          {/each}
        </div>

        {#if netTab === 'join'}
          <div class="join-form">
            <div class="form-intro">
              <span class="form-step">03</span>
              <div><h3>{S.joinIntroTitle}</h3><p>{S.joinIntro}</p></div>
            </div>
            <label class="field-label" for="join-address">{S.address}</label>
            <div class="address-field">
              <Icon name="wifi" size={19} />
              <input id="join-address" class="text-input" bind:value={address} placeholder="192.168.1.25:47321" inputmode="url" autocomplete="off" autocapitalize="off" spellcheck="false" />
            </div>
            <label class="field-label" for="join-name">{S.name}</label>
            <input id="join-name" class="text-input" bind:value={playerName} maxlength="20" autocomplete="off" placeholder={S.namePlaceholder} />
            <div class="form-hint"><Icon name="info" size={15} /> {S.joinHint}</div>
          </div>
        {:else}
          <div class="setup-body">
            <div class="name-row">
              <div>
                <label class="field-label" for="setup-name">{S.name}</label>
                <input id="setup-name" class="text-input" bind:value={playerName} maxlength="20" autocomplete="off" placeholder={S.namePlaceholder} />
              </div>
              <span class="name-badge"><Icon name="crown" size={15} /> {S.hostBadge}</span>
            </div>

            {#if mode === 'durak'}
              <div class="setting-block">
                <div class="setting-title"><span>{S.deck}</span><small>{S.deckHints[deckSize]}</small></div>
                <div class="seg-row deck-seg" role="group" aria-label={S.deckAria}>
                  {#each deckOptions as opt}
                    <button class="seg" class:active={deckSize === opt.value} type="button" onclick={() => { deckSize = opt.value; playSound('select'); }} aria-pressed={deckSize === opt.value}>
                      <b>{opt.label}</b><small>{opt.hint}</small>
                    </button>
                  {/each}
                </div>
              </div>
              <div class="setting-row toggle-row">
                <div><strong>{S.transfer}</strong><small>{S.transferHint}</small></div>
                <button class="switch" class:on={transferable} type="button" role="switch" aria-checked={transferable} aria-label={S.transferAria} onclick={() => { transferable = !transferable; playSound('select'); }}><span></span></button>
              </div>
            {:else}
              <div class="poker-specs">
                <div class="spec"><span>{S.stackSpec}</span><b>1 000</b><small>{S.chips}</small></div>
                <div class="spec"><span>{S.blindsSpec}</span><b>10 / 20</b><small>{S.growth}</small></div>
                <div class="spec"><span>{S.format}</span><b>No-Limit</b><small>{S.noLimit}</small></div>
              </div>
            {/if}

            <div class="setting-block">
              <div class="setting-title"><span>{S.maxPlayers}</span><small>{S.maxPlayersHint}</small></div>
              <div class="seg-row players-seg" role="group" aria-label={S.maxPlayers}>
                {#each playerOptions as n}
                  <button class="seg" class:active={maxPlayers === n} type="button" onclick={() => { maxPlayers = n; playSound('select'); }} aria-pressed={maxPlayers === n}><b>{n}</b></button>
                {/each}
              </div>
            </div>

            <div class="luck-block">
              <div class="luck-head">
                <div>
                  <strong><Icon name="sparkles" size={17} /> {S.luck}</strong>
                  <small>{mode === 'durak' ? S.luckDurak : S.luckPoker}</small>
                </div>
                <div class="luck-value" aria-live="polite">{luckPercent}<span>%</span></div>
              </div>
              <input class="luck-slider" type="range" min="0" max="15" step="1" bind:value={luckPercent} aria-label={S.luckAria} style={`--fill:${(luckPercent / 15) * 100}%`} />
              <div class="luck-scale">{#each S.luckScale as label}<span>{label}</span>{/each}</div>
            </div>
          </div>
        {/if}

        <div class="setup-footer">
          <div class="summary-line">
            {#if netTab === 'join'}
              <span class="online-dot"></span><span>{S.summaryJoin}</span>
            {:else if mode === 'durak'}
              <span>{S.cardsShort(deckSize)}</span><i></i><span>{transferable ? S.transferShort : S.noTransferShort}</span><i></i><span>{S.upTo(maxPlayers)}</span>
            {:else}
              <span>{S.holdem}</span><i></i><span>{S.stackShort}</span><i></i><span>{S.upTo(maxPlayers)}</span>
            {/if}
          </div>
          <button class="btn btn-primary btn-lg btn-block submit-btn" type="submit" disabled={app.busy}>
            {#if app.busy}<span class="spinner"></span> {S.busy}
            {:else}<Icon name={ctaIcon} size={21} /> {ctaLabel} <Icon name="arrow-right" size={19} />{/if}
          </button>
          {#if netTab === 'host'}
            <p class="footnote"><Icon name="info" size={14} /> {S.footHost}</p>
          {:else if netTab === 'bots'}
            <p class="footnote"><Icon name="info" size={14} /> {S.footBots}</p>
          {:else}
            <p class="footnote"><Icon name="lock" size={14} /> {S.footJoin}</p>
          {/if}
        </div>
      </form>
    </div>
  </main>
</section>

<style>
  .picker-screen {
    position: relative;
    height: 100dvh;
    overflow-y: auto;
    background:
      radial-gradient(ellipse at 48% -10%, rgba(231, 165, 77, 0.14), transparent 48%),
      radial-gradient(ellipse at 108% 70%, rgba(47, 91, 71, 0.32), transparent 44%),
      linear-gradient(160deg, #131914 0%, #0a0e0c 52%, #070a08 100%);
    isolation: isolate;
  }
  .picker-atmosphere {
    position: absolute;
    inset: 0;
    pointer-events: none;
    z-index: -1;
    opacity: 0.5;
    background-image:
      repeating-linear-gradient(0deg, transparent 0 3px, rgba(255, 231, 187, 0.014) 3px 4px),
      radial-gradient(circle at 22% 18%, rgba(255, 216, 154, 0.06), transparent 33%);
  }
  .picker-atmosphere::after {
    content: '';
    position: absolute;
    inset: 0;
    opacity: 0.26;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='200' height='200'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='.8' numOctaves='2'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)' opacity='.4'/%3E%3C/svg%3E");
    mix-blend-mode: soft-light;
  }

  .sub-top {
    position: sticky;
    top: 0;
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: calc(17px + var(--safe-top)) calc(30px + var(--safe-right)) 10px calc(30px + var(--safe-left));
    background: linear-gradient(180deg, rgba(9, 13, 11, 0.85) 0%, rgba(9, 13, 11, 0.3) 72%, transparent 100%);
    backdrop-filter: blur(6px);
    -webkit-backdrop-filter: blur(6px);
  }
  .back-btn { color: var(--cream-soft); gap: 5px; padding-left: 7px; }
  .sub-brand { opacity: 0.86; }
  .sub-sound { background: transparent; color: var(--cream-soft); width: 40px; height: 40px; }
  .sub-sound:hover { background: rgba(255, 255, 255, 0.07) !important; }

  .picker-main {
    position: relative;
    z-index: 2;
    width: min(1180px, 100%);
    margin: 0 auto;
    padding: 6px calc(28px + var(--safe-right)) 32px calc(28px + var(--safe-left));
  }
  .picker-heading {
    margin: 2px 0 15px;
    animation: fade-up 0.55s cubic-bezier(0.2, 0.75, 0.2, 1) both;
  }
  .picker-heading h1 {
    margin-top: 6px;
    font-family: var(--font-display);
    font-size: clamp(35px, 4.3vw, 47px);
    font-weight: 400;
    line-height: 1.05;
    letter-spacing: 0.005em;
    color: #f7ead5;
    text-shadow: 0 4px 24px rgba(0, 0, 0, 0.35);
  }
  .picker-heading p {
    max-width: 650px;
    margin-top: 7px;
    color: var(--muted);
    font-size: 13.5px;
    line-height: 1.6;
  }

  .picker-layout {
    display: grid;
    grid-template-columns: minmax(0, 0.94fr) minmax(0, 1.06fr);
    gap: 20px;
    align-items: start;
  }
  .picker-left { min-width: 0; }

  .games-label {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    margin: 0 4px 10px;
    color: var(--amber);
    font-family: var(--font-label);
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.18em;
    text-transform: uppercase;
  }
  .games-hint {
    color: var(--faint);
    font-family: var(--font-body);
    font-size: 11px;
    font-weight: 500;
    letter-spacing: 0.01em;
    text-transform: none;
  }
  .game-choice {
    display: flex;
    flex-direction: column;
    gap: 13px;
  }
  .solitaire-teaser {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    margin-top: 11px;
    padding: 12px 14px;
    border: 1px solid rgba(244, 223, 189, 0.14);
    border-radius: 14px;
    background:
      radial-gradient(ellipse at 15% 20%, rgba(174, 205, 162, 0.12), transparent 45%),
      linear-gradient(135deg, rgba(22, 45, 33, 0.8), rgba(9, 15, 11, 0.7));
    color: var(--cream);
    text-align: left;
    box-shadow: 0 12px 26px rgba(0, 0, 0, 0.2), inset 0 1px 0 rgba(255, 255, 255, 0.05);
    transition: transform 0.18s ease, border-color 0.18s ease, background 0.18s ease;
    animation: fade-up 0.55s cubic-bezier(0.2, 0.75, 0.2, 1) both;
    animation-delay: 0.1s;
  }
  .solitaire-teaser:hover:not(:disabled) {
    transform: translateY(-2px);
    border-color: rgba(255, 207, 140, 0.45);
    background:
      radial-gradient(ellipse at 15% 20%, rgba(174, 205, 162, 0.18), transparent 45%),
      linear-gradient(135deg, rgba(28, 57, 42, 0.9), rgba(11, 19, 14, 0.82));
  }
  .teaser-spider {
    flex: 0 0 auto;
    display: grid;
    place-items: center;
    width: 48px;
    height: 48px;
    border: 1px solid rgba(244, 223, 189, 0.2);
    border-radius: 12px;
    background: radial-gradient(circle at 35% 25%, #416652, #1a2d22);
    color: #e4c38c;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.1);
  }
  .teaser-copy { display: flex; flex-direction: column; gap: 1px; min-width: 0; flex: 1; }
  .teaser-copy small { color: var(--amber); font-family: var(--font-label); font-size: 8.5px; font-weight: 600; letter-spacing: 0.12em; text-transform: uppercase; line-height: 1.2; }
  .teaser-copy strong { color: #f5e7d0; font-family: var(--font-display); font-size: 21px; font-weight: 400; line-height: 1.1; }
  .teaser-copy > span { color: #a9a08f; font-size: 10.5px; line-height: 1.4; }
  .teaser-go { flex: 0 0 auto; display: inline-flex; align-items: center; gap: 4px; color: #f0cc94; font-family: var(--font-label); font-size: 10px; font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; white-space: nowrap; }
  .game-tile {
    position: relative;
    display: flex;
    align-items: stretch;
    width: 100%;
    min-height: 202px;
    padding: 0;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    overflow: hidden;
    color: var(--cream);
    text-align: left;
    background:
      linear-gradient(130deg, rgba(255, 255, 255, 0.045), transparent 36%),
      linear-gradient(140deg, #1a211c 0%, #111612 100%);
    box-shadow: 0 16px 36px rgba(0, 0, 0, 0.25), inset 0 1px 0 rgba(255, 255, 255, 0.055);
    transition: transform 0.2s cubic-bezier(0.2, 0.8, 0.2, 1), border-color 0.2s ease, box-shadow 0.2s ease, background 0.2s ease;
    animation: fade-up 0.55s cubic-bezier(0.2, 0.75, 0.2, 1) both;
    animation-delay: 0.06s;
    -webkit-user-select: none;
    user-select: none;
  }
  .game-tile:nth-child(2) { animation-delay: 0.12s; }
  .game-tile:hover:not(:disabled) {
    transform: translateY(-3px);
    border-color: rgba(255, 213, 150, 0.34);
    box-shadow: 0 22px 42px rgba(0, 0, 0, 0.34), inset 0 1px 0 rgba(255, 255, 255, 0.075);
  }
  .game-tile.active {
    border-color: rgba(255, 200, 123, 0.72);
    background:
      linear-gradient(130deg, rgba(255, 205, 137, 0.11), transparent 40%),
      linear-gradient(140deg, #222b22 0%, #131b15 100%);
    box-shadow:
      0 22px 46px rgba(0, 0, 0, 0.34),
      0 0 0 1px rgba(231, 165, 77, 0.13),
      inset 0 1px 0 rgba(255, 255, 255, 0.085);
  }
  .game-tile:disabled { cursor: not-allowed; }
  .tile-art {
    position: relative;
    flex: 0 0 146px;
    min-height: 100%;
    overflow: hidden;
    background:
      radial-gradient(circle at 43% 42%, rgba(231, 174, 95, 0.26), transparent 54%),
      linear-gradient(150deg, #283f32 0%, #12271e 60%, #0d1b15 100%);
  }
  .game-tile.poker .tile-art {
    background:
      radial-gradient(circle at 45% 44%, rgba(209, 117, 70, 0.24), transparent 54%),
      linear-gradient(150deg, #3b2920 0%, #231917 60%, #160f0e 100%);
  }
  .tile-art::after {
    content: '';
    position: absolute;
    inset: 0;
    opacity: 0.26;
    background-image: repeating-linear-gradient(45deg, transparent 0 5px, rgba(255, 232, 191, 0.14) 5px 6px);
    mix-blend-mode: overlay;
  }
  .art-glow {
    position: absolute;
    left: 50%;
    top: 50%;
    width: 170px;
    height: 170px;
    transform: translate(-50%, -50%);
    border-radius: 50%;
    background: radial-gradient(circle, rgba(255, 206, 136, 0.2), transparent 66%);
  }
  .fan-card {
    position: absolute;
    left: 50%;
    top: 50%;
    width: 62px;
    height: 88px;
    margin-left: -31px;
    margin-top: -44px;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    padding: 8px 7px;
    border-radius: 6px;
    border: 1px solid #f0e4cc;
    background:
      linear-gradient(110deg, transparent 30%, rgba(255, 255, 255, 0.3) 44%, transparent 56%),
      linear-gradient(160deg, #fffaf0 0%, #e8d9c0 100%);
    color: #171b18;
    font-family: Georgia, 'Times New Roman', serif;
    font-weight: 700;
    line-height: 0.9;
    box-shadow: 0 10px 18px rgba(0, 0, 0, 0.42), 0 1px 0 rgba(255, 255, 255, 0.7) inset;
    z-index: 1;
    transition: transform 0.28s cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .fan-card b { font-size: 23px; letter-spacing: -0.07em; }
  .fan-card i { margin-top: 2px; font-size: 17px; font-style: normal; }
  .fan-card.fc1 { transform: rotate(-19deg) translate(-36px, 7px); color: #b4312b; }
  .fan-card.fc2 { transform: rotate(-1deg) translate(-1px, -6px); }
  .fan-card.fc3 { transform: rotate(19deg) translate(34px, 8px); color: #b4312b; }
  .game-tile:hover .fc1, .game-tile.active .fc1 { transform: rotate(-24deg) translate(-43px, 4px); }
  .game-tile:hover .fc2, .game-tile.active .fc2 { transform: rotate(-2deg) translate(-1px, -11px); }
  .game-tile:hover .fc3, .game-tile.active .fc3 { transform: rotate(24deg) translate(41px, 5px); }
  .game-tile.poker .fan-card.fc1,
  .game-tile.poker .fan-card.fc2 { color: #171b18; }
  .game-tile.poker .fc1 { transform: rotate(-11deg) translate(-27px, 3px); }
  .game-tile.poker .fc2 { transform: rotate(8deg) translate(12px, -2px); }
  .game-tile.poker:hover .fc1 { transform: rotate(-15deg) translate(-32px, 1px); }
  .game-tile.poker:hover .fc2 { transform: rotate(11deg) translate(15px, -4px); }
  .poker-chip {
    position: absolute;
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 50%;
    border: 3px dashed #f4d6a0;
    background: #9b3e31;
    color: #ffe2b5;
    font-family: var(--font-label);
    font-size: 9px;
    font-weight: 700;
    letter-spacing: 0.02em;
    box-shadow: 0 5px 9px rgba(0, 0, 0, 0.4), inset 0 0 0 2px #742b22;
    z-index: 2;
  }
  .poker-chip.c1 { left: 17px; bottom: 18px; transform: rotate(-14deg); }
  .poker-chip.c2 { right: 13px; top: 21px; background: #31513d; border-color: #d4bd8e; box-shadow: 0 5px 9px rgba(0, 0, 0, 0.4), inset 0 0 0 2px #20392b; transform: rotate(13deg); }

  .tile-copy {
    flex: 1;
    min-width: 0;
    padding: 21px 21px 18px 21px;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
  }
  .tile-index {
    font-family: var(--font-label);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.18em;
    color: var(--amber);
    opacity: 0.86;
  }
  .tile-copy h2 {
    margin-top: 6px;
    font-family: var(--font-display);
    font-size: clamp(24px, 2.45vw, 30px);
    font-weight: 400;
    line-height: 1.08;
    color: #f7ebd7;
  }
  .tile-copy p {
    max-width: 310px;
    margin-top: 9px;
    color: #b8b0a0;
    font-size: 12.5px;
    line-height: 1.56;
  }
  .tile-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 7px 13px;
    margin-top: auto;
    padding-top: 12px;
    color: #c4b8a3;
    font-family: var(--font-label);
    font-size: 10.5px;
    font-weight: 500;
    letter-spacing: 0.075em;
    text-transform: uppercase;
  }
  .tile-meta span { display: inline-flex; align-items: center; gap: 5px; white-space: nowrap; }
  .tile-meta :global(svg) { color: var(--amber); opacity: 0.8; }
  .tile-check {
    position: absolute;
    top: 14px;
    right: 14px;
    width: 26px;
    height: 26px;
    display: grid;
    place-items: center;
    border: 1px solid rgba(244, 223, 189, 0.22);
    border-radius: 50%;
    background: rgba(5, 9, 7, 0.35);
    color: #1b140b;
    transition: background 0.18s ease, border-color 0.18s ease;
  }
  .tile-check.on {
    background: var(--amber);
    border-color: #ffd592;
    box-shadow: 0 0 15px rgba(231, 165, 77, 0.3);
  }

  .setup-card {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    padding: 15px 21px 16px;
    border-radius: var(--radius);
    animation: fade-up 0.55s cubic-bezier(0.2, 0.75, 0.2, 1) both;
    animation-delay: 0.1s;
  }
  .net-tabs {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 4px;
    padding: 4px;
    margin-bottom: 13px;
    border: 1px solid rgba(244, 223, 189, 0.09);
    border-radius: 11px;
    background: rgba(4, 8, 6, 0.42);
  }
  .net-tab {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    min-height: 39px;
    padding: 0 7px;
    border: 1px solid transparent;
    border-radius: 8px;
    background: transparent;
    color: #9e998e;
    font-family: var(--font-label);
    font-size: 12.5px;
    font-weight: 500;
    letter-spacing: 0.045em;
    line-height: 1.15;
    text-align: center;
    transition: background 0.18s ease, color 0.18s ease, border-color 0.18s ease, box-shadow 0.18s ease;
  }
  .net-tab:hover:not(:disabled) { color: var(--cream); background: rgba(255, 255, 255, 0.045); }
  .net-tab.active {
    color: #1b140b;
    background: linear-gradient(180deg, #f0b563, #dc9942);
    border-color: rgba(255, 221, 163, 0.8);
    font-weight: 700;
    box-shadow: 0 5px 14px rgba(208, 129, 43, 0.22), inset 0 1px 0 rgba(255, 255, 255, 0.32);
  }
  .net-tab:disabled { opacity: 0.5; cursor: not-allowed; }

  .name-row {
    display: flex;
    align-items: flex-end;
    gap: 10px;
  }
  .name-row > div { flex: 1; min-width: 0; }
  .name-badge {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 48px;
    padding: 0 12px;
    border: 1px solid rgba(231, 165, 77, 0.17);
    border-radius: 10px;
    background: rgba(231, 165, 77, 0.07);
    color: var(--amber-light);
    font-family: var(--font-label);
    font-size: 10px;
    font-weight: 500;
    letter-spacing: 0.085em;
    text-transform: uppercase;
    white-space: nowrap;
  }

  .setup-body { display: flex; flex-direction: column; gap: 12px; }
  .setting-block { display: flex; flex-direction: column; gap: 7px; }
  .setting-title {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 10px;
    color: var(--cream-soft);
    font-family: var(--font-label);
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.13em;
    text-transform: uppercase;
  }
  .setting-title small {
    color: var(--faint);
    font-family: var(--font-body);
    font-size: 10.5px;
    font-weight: 500;
    letter-spacing: 0.01em;
    text-transform: none;
  }
  .seg-row { display: flex; gap: 6px; }
  .seg {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    min-width: 0;
    min-height: 50px;
    padding: 5px 6px;
    border: 1px solid rgba(244, 223, 189, 0.12);
    border-radius: 9px;
    background: rgba(7, 11, 9, 0.45);
    color: var(--cream-soft);
    font-family: var(--font-label);
    transition: background 0.17s ease, border-color 0.17s ease, color 0.17s ease, transform 0.17s ease;
  }
  .seg:hover { border-color: rgba(255, 213, 150, 0.36); background: rgba(255, 255, 255, 0.045); }
  .seg:active { transform: scale(0.975); }
  .seg b { font-size: 18px; font-weight: 600; line-height: 1; letter-spacing: 0.02em; }
  .seg small {
    color: var(--faint);
    font-family: var(--font-body);
    font-size: 9.5px;
    font-weight: 500;
    line-height: 1.15;
    letter-spacing: 0;
  }
  .seg.active {
    border-color: rgba(255, 203, 130, 0.72);
    background: linear-gradient(180deg, rgba(104, 72, 33, 0.7), rgba(48, 34, 18, 0.7));
    color: var(--amber-light);
    box-shadow: inset 0 1px 0 rgba(255, 238, 202, 0.13), 0 0 0 1px rgba(231, 165, 77, 0.08);
  }
  .seg.active small { color: #d6bd91; }
  .players-seg .seg { min-height: 42px; }
  .players-seg .seg b { font-size: 17px; }

  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 10px 13px;
    border: 1px solid rgba(244, 223, 189, 0.09);
    border-radius: 10px;
    background: rgba(5, 9, 7, 0.3);
  }
  .setting-row strong {
    display: block;
    font-family: var(--font-label);
    font-size: 12.5px;
    font-weight: 600;
    letter-spacing: 0.07em;
    text-transform: uppercase;
    color: var(--cream-soft);
  }
  .setting-row small {
    display: block;
    margin-top: 2px;
    color: var(--faint);
    font-size: 11px;
    line-height: 1.35;
  }
  .switch {
    position: relative;
    flex: 0 0 auto;
    width: 47px;
    height: 27px;
    padding: 0;
    border: 1px solid rgba(244, 223, 189, 0.2);
    border-radius: 99px;
    background: rgba(5, 8, 7, 0.82);
    transition: background 0.2s ease, border-color 0.2s ease;
  }
  .switch span {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 19px;
    height: 19px;
    border-radius: 50%;
    background: #a7a08f;
    box-shadow: 0 2px 5px rgba(0, 0, 0, 0.4);
    transition: transform 0.2s cubic-bezier(0.2, 0.8, 0.2, 1), background 0.2s ease;
  }
  .switch.on {
    border-color: rgba(255, 203, 130, 0.75);
    background: linear-gradient(180deg, #bc8138, #96703c);
  }
  .switch.on span { transform: translateX(20px); background: #fff1d5; }

  .poker-specs {
    display: grid;
    grid-template-columns: 1fr 1.25fr 1fr;
    gap: 7px;
  }
  .spec {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    padding: 10px 10px 9px;
    border: 1px solid rgba(244, 223, 189, 0.09);
    border-radius: 9px;
    background: rgba(5, 9, 7, 0.32);
  }
  .spec span {
    font-family: var(--font-label);
    font-size: 9px;
    font-weight: 500;
    letter-spacing: 0.11em;
    text-transform: uppercase;
    color: var(--faint);
  }
  .spec b {
    font-family: var(--font-label);
    font-size: 17px;
    font-weight: 600;
    color: var(--amber-light);
    letter-spacing: 0.01em;
    line-height: 1.2;
    white-space: nowrap;
  }
  .spec small { color: #8b867a; font-size: 9px; line-height: 1.3; }

  .luck-block {
    padding: 10px 13px 8px;
    border: 1px solid rgba(244, 223, 189, 0.09);
    border-radius: 10px;
    background: linear-gradient(130deg, rgba(52, 39, 24, 0.38), rgba(5, 9, 7, 0.28));
  }
  .luck-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .luck-head strong {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-family: var(--font-label);
    font-size: 13px;
    font-weight: 600;
    letter-spacing: 0.09em;
    text-transform: uppercase;
    color: var(--amber-light);
  }
  .luck-head small {
    display: block;
    max-width: 330px;
    margin-top: 2px;
    color: #a9a08e;
    font-size: 10.5px;
    line-height: 1.4;
  }
  .luck-value {
    flex: 0 0 auto;
    font-family: var(--font-display);
    font-size: 31px;
    line-height: 1;
    color: var(--amber-light);
    text-shadow: 0 0 20px rgba(231, 165, 77, 0.28);
  }
  .luck-value span { font-family: var(--font-label); font-size: 17px; margin-left: 1px; opacity: 0.75; }
  .luck-slider {
    --fill: 47%;
    -webkit-appearance: none;
    appearance: none;
    display: block;
    width: 100%;
    height: 24px;
    margin: 5px 0 0;
    background: transparent;
    cursor: pointer;
  }
  .luck-slider::-webkit-slider-runnable-track {
    height: 5px;
    border-radius: 99px;
    background: linear-gradient(90deg, var(--amber) 0%, var(--amber) var(--fill), rgba(244, 223, 189, 0.16) var(--fill), rgba(244, 223, 189, 0.16) 100%);
  }
  .luck-slider::-webkit-slider-thumb {
    -webkit-appearance: none;
    appearance: none;
    width: 19px;
    height: 19px;
    margin-top: -7px;
    border-radius: 50%;
    border: 2px solid #24180c;
    background: radial-gradient(circle at 35% 30%, #fff1d1, #e9a950 72%);
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.5), 0 0 0 3px rgba(231, 165, 77, 0.18);
  }
  .luck-slider::-moz-range-track { height:5px; border-radius:99px; background: rgba(244,223,189,.16); }
  .luck-slider::-moz-range-progress { height:5px; border-radius:99px; background: var(--amber); }
  .luck-slider::-moz-range-thumb { width:17px; height:17px; border:2px solid #24180c; border-radius:50%; background:#e9a950; }
  .luck-scale {
    display: flex;
    justify-content: space-between;
    color: var(--faint);
    font-size: 9.5px;
    line-height: 1.2;
  }

  .join-form { display: flex; flex-direction: column; gap: 0; }
  .form-intro {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    margin-bottom: 17px;
    padding: 13px 13px 12px;
    border: 1px solid rgba(244, 223, 189, 0.09);
    border-radius: 10px;
    background: rgba(5, 9, 7, 0.28);
  }
  .form-step {
    flex: 0 0 auto;
    font-family: var(--font-label);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.1em;
    color: var(--amber);
    padding-top: 3px;
  }
  .form-intro h3 {
    font-family: var(--font-display);
    font-size: 19px;
    font-weight: 400;
    color: #f4e7d2;
    line-height: 1.2;
  }
  .form-intro p { margin-top: 4px; color: var(--muted); font-size: 11.5px; line-height: 1.45; }
  .join-form .field-label { margin-top: 13px; }
  .address-field { position: relative; }
  .address-field :global(svg) {
    position: absolute;
    left: 14px;
    top: 50%;
    transform: translateY(-50%);
    color: var(--amber);
    pointer-events: none;
  }
  .address-field .text-input { padding-left: 43px; font-family: 'Manrope Variable', monospace; letter-spacing: 0.015em; }
  .form-hint {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 11px;
    color: var(--faint);
    font-size: 10.5px;
    line-height: 1.4;
  }

  .join-guide {
    padding: 24px 22px 21px;
    animation: fade-up 0.55s cubic-bezier(0.2, 0.75, 0.2, 1) both;
    animation-delay: 0.06s;
  }
  .guide-head { display: flex; align-items: center; gap: 16px; }
  .guide-art {
    position: relative;
    flex: 0 0 auto;
    display: grid;
    place-items: center;
    width: 82px;
    height: 82px;
    border-radius: 50%;
    border: 1px solid rgba(231, 165, 77, 0.23);
    background: radial-gradient(circle at 38% 28%, rgba(60, 98, 77, 0.75), rgba(17, 34, 26, 0.88));
    color: var(--amber-light);
    box-shadow: 0 0 0 8px rgba(231, 165, 77, 0.035), inset 0 0 20px rgba(0, 0, 0, 0.25);
  }
  .signal-ring {
    position: absolute;
    border-radius: 50%;
    border: 1px solid rgba(255, 207, 142, 0.34);
  }
  .signal-ring.r1 { inset: -10px; animation: ring-breathe 3s ease-in-out infinite; }
  .signal-ring.r2 { inset: -22px; opacity: 0.55; animation: ring-breathe 3s ease-in-out infinite 0.4s; }
  .signal-ring.r3 { inset: -35px; opacity: 0.28; animation: ring-breathe 3s ease-in-out infinite 0.8s; }
  .guide-head h2 {
    margin-top: 5px;
    font-family: var(--font-display);
    font-size: clamp(23px, 2.2vw, 30px);
    font-weight: 400;
    line-height: 1.13;
    color: #f6e9d4;
  }
  .guide-steps {
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 15px;
    margin: 29px 0 0;
    padding: 0;
  }
  .guide-steps li { display: flex; align-items: flex-start; gap: 13px; }
  .guide-steps b {
    flex: 0 0 auto;
    display: grid;
    place-items: center;
    width: 29px;
    height: 29px;
    border-radius: 50%;
    border: 1px solid rgba(231, 165, 77, 0.33);
    background: rgba(231, 165, 77, 0.09);
    color: var(--amber-light);
    font-family: var(--font-label);
    font-size: 13px;
    font-weight: 600;
  }
  .guide-steps strong {
    display: block;
    font-family: var(--font-label);
    font-size: 14px;
    font-weight: 600;
    letter-spacing: 0.03em;
    color: var(--cream);
    line-height: 1.25;
  }
  .guide-steps span { display: block; margin-top: 2px; color: var(--muted); font-size: 12px; line-height: 1.5; }
  .guide-note {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    margin-top: 23px;
    padding-top: 15px;
    border-top: 1px solid var(--line);
    color: var(--faint);
    font-size: 11px;
    line-height: 1.5;
  }
  .guide-note :global(svg) { flex: 0 0 auto; margin-top: 1px; color: var(--amber); opacity: 0.8; }

  .setup-footer { margin-top: 13px; }
  .summary-line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 9px;
    margin-bottom: 8px;
    color: #b7ad9b;
    font-family: var(--font-label);
    font-size: 10.5px;
    font-weight: 500;
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }
  .summary-line i { width: 3px; height: 3px; border-radius: 50%; background: var(--amber); opacity: .7; }
  .online-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #93c59d;
    box-shadow: 0 0 8px rgba(147, 197, 157, 0.7);
  }
  .submit-btn { letter-spacing: 0.085em; justify-content: center; gap: 11px; min-height: 52px; }
  .submit-btn .spinner { width: 18px; height: 18px; }
  .footnote {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    margin-top: 7px;
    color: var(--faint);
    font-size: 10.5px;
    line-height: 1.45;
  }
  .footnote :global(svg) { flex: 0 0 auto; margin-top: 1px; color: var(--amber); opacity: 0.8; }

  @keyframes ring-breathe {
    0%, 100% { transform: scale(0.97); opacity: 0.34; }
    50% { transform: scale(1.02); opacity: 0.72; }
  }

  @media (max-width: 980px) {
    .picker-layout { grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.1fr); gap: 14px; }
    .tile-art { flex-basis: 112px; }
    .fan-card { width: 54px; height: 78px; margin-left: -27px; margin-top: -39px; padding: 7px 6px; }
    .fan-card b { font-size: 20px; }
    .fan-card i { font-size: 15px; }
    .fan-card.fc1 { transform: rotate(-19deg) translate(-27px, 7px); }
    .fan-card.fc3 { transform: rotate(19deg) translate(25px, 8px); }
    .game-tile:hover .fc1, .game-tile.active .fc1 { transform: rotate(-24deg) translate(-33px, 4px); }
    .game-tile:hover .fc3, .game-tile.active .fc3 { transform: rotate(24deg) translate(30px, 5px); }
    .poker-chip { width: 30px; height: 30px; font-size: 8px; }
    .poker-chip.c1 { left: 7px; bottom: 16px; }
    .poker-chip.c2 { right: 6px; top: 17px; }
    .tile-copy { padding: 18px 15px 15px; }
    .tile-copy p { font-size: 11.5px; }
    .tile-meta { font-size: 9.5px; gap: 5px 9px; }
    .setup-card { padding: 16px 16px 17px; }
    .name-badge { font-size: 9px; padding: 0 9px; }
    .poker-specs { grid-template-columns: 1fr 1.2fr 1fr; }
    .spec { padding: 8px 8px 7px; }
    .spec b { font-size: 15px; }
  }

  @media (max-width: 760px) {
    .sub-top { padding: calc(11px + var(--safe-top)) calc(15px + var(--safe-right)) 6px calc(15px + var(--safe-left)); }
    .back-btn span { display: none; }
    .back-btn { width: 40px; min-height: 40px; padding: 0; border-radius: 50%; }
    .picker-main { padding: 4px calc(14px + var(--safe-right)) 30px calc(14px + var(--safe-left)); }
    .picker-heading { margin: 3px 3px 15px; }
    .picker-heading h1 { font-size: clamp(30px, 9vw, 39px); margin-top: 7px; }
    .picker-heading p { font-size: 12.5px; line-height: 1.52; margin-top: 8px; }
    .eyebrow { font-size: 10.5px; letter-spacing: 0.18em; gap: 8px; }
    .eyebrow::before { width: 20px; }
    .picker-layout { display: flex; flex-direction: column; gap: 13px; align-items: stretch; }
    .picker-layout.join-layout .setup-card { order: 1; }
    .picker-layout.join-layout .picker-left { order: 2; }
    .picker-left { width: 100%; }
    .games-label { margin: 0 3px 7px; font-size: 10.5px; }
    .games-hint { font-size: 10px; }
    .game-choice { flex-direction: row; gap: 9px; }
    .game-tile { flex: 1 1 0; flex-direction: column; min-height: 0; min-width: 0; }
    .tile-art { flex: 0 0 120px; width: 100%; min-height: 120px; }
    .fan-card { width: 49px; height: 70px; margin-left: -24px; margin-top: -35px; padding: 6px 5px; border-radius: 5px; }
    .fan-card b { font-size: 18px; }
    .fan-card i { font-size: 13px; }
    .fan-card.fc1 { transform: rotate(-18deg) translate(-24px, 6px); }
    .fan-card.fc2 { transform: rotate(-1deg) translate(-1px, -5px); }
    .fan-card.fc3 { transform: rotate(18deg) translate(23px, 6px); }
    .game-tile:hover .fc1, .game-tile.active .fc1 { transform: rotate(-22deg) translate(-28px, 4px); }
    .game-tile:hover .fc2, .game-tile.active .fc2 { transform: rotate(-1deg) translate(-1px, -9px); }
    .game-tile:hover .fc3, .game-tile.active .fc3 { transform: rotate(22deg) translate(27px, 4px); }
    .poker-chip { width: 25px; height: 25px; font-size: 7px; border-width: 2px; }
    .poker-chip.c1 { left: 9px; bottom: 9px; }
    .poker-chip.c2 { right: 8px; top: 11px; }
    .tile-copy { padding: 13px 12px 12px; width: 100%; }
    .tile-copy h2 { font-size: clamp(20px, 5.5vw, 25px); margin-top: 4px; }
    .tile-copy p { margin-top: 6px; font-size: 11px; line-height: 1.48; min-height: 48px; }
    .tile-meta { padding-top: 9px; gap: 4px 8px; font-size: 8.5px; flex-direction: column; }
    .tile-meta :global(svg) { width: 12px; height: 12px; }
    .tile-check { top: 9px; right: 9px; width: 22px; height: 22px; }
    .tile-index { font-size: 9px; }
    .setup-card { padding: 13px 13px 15px; }
    .net-tabs { margin-bottom: 15px; }
    .net-tab { min-height: 42px; font-size: 11.5px; gap: 5px; letter-spacing: 0.035em; }
    .net-tab :global(svg) { width: 15px; height: 15px; }
    .name-row { align-items: flex-end; gap: 7px; }
    .name-badge { height: 48px; padding: 0 8px; font-size: 0; gap: 0; }
    .name-badge :global(svg) { width: 17px; height: 17px; }
    .setup-body { gap: 14px; }
    .setting-row small { font-size: 10.5px; }
    .poker-specs { gap: 5px; }
    .spec { padding: 8px 7px; }
    .spec span { font-size: 8px; letter-spacing: 0.06em; }
    .spec b { font-size: 14px; }
    .spec small { font-size: 8px; }
    .luck-head small { font-size: 10px; max-width: 240px; }
    .luck-value { font-size: 28px; }
    .join-guide { padding: 18px 16px; }
    .guide-art { width: 62px; height: 62px; }
    .guide-art :global(svg) { width: 30px; height: 30px; }
    .guide-head { gap: 12px; }
    .guide-head h2 { font-size: 23px; }
    .guide-steps { margin-top: 22px; gap: 13px; }
    .guide-steps span { font-size: 11.5px; }
    .guide-note { margin-top: 18px; }
    .form-intro { padding: 11px; gap: 9px; margin-bottom: 14px; }
    .form-intro h3 { font-size: 17px; }
    .submit-btn { min-height: 54px; font-size: 14.5px; }
    .footnote { font-size: 10px; }
  }

  @media (max-width: 430px) {
    .net-tab :global(svg) { display: none; }
    .net-tab { font-size: 11.5px; padding: 0 3px; letter-spacing: 0.025em; }
  }

  @media (max-width: 350px) {
    .game-choice { flex-direction: column; }
    .game-tile { flex-direction: row; }
    .tile-art { flex: 0 0 102px; min-height: 160px; height: auto; }
    .tile-copy p { min-height: 0; }
    .net-tab { font-size: 10.5px; }
    .poker-specs { grid-template-columns: 1fr 1fr; }
    .spec:last-child { display: none; }
  }

  @media (max-height: 740px) and (min-width: 761px) {
    .picker-heading { margin-top: 0; margin-bottom: 14px; }
    .picker-heading h1 { font-size: 37px; }
    .picker-heading p { margin-top: 6px; font-size: 12.5px; }
    .game-tile { min-height: 168px; }
    .tile-copy { padding: 15px 17px 14px; }
    .tile-copy p { margin-top: 6px; font-size: 11.5px; }
    .tile-meta { padding-top: 9px; }
    .setup-card { padding: 14px 17px 15px; }
    .net-tabs { margin-bottom: 13px; }
    .setup-body { gap: 11px; }
    .setting-row { padding: 8px 11px; }
    .luck-block { padding: 9px 11px 6px; }
    .setup-footer { margin-top: 12px; }
    .footnote { margin-top: 7px; }
  }
  @media (max-width: 640px) {
    .solitaire-teaser { gap: 9px; margin-top: 9px; padding: 9px 10px; border-radius: 12px; }
    .teaser-spider { width: 39px; height: 39px; border-radius: 10px; }
    .teaser-spider :global(svg) { width: 25px; height: 25px; }
    .teaser-copy strong { font-size: 19px; }
    .teaser-copy > span { display: none; }
    .teaser-go { font-size: 9px; }
  }
</style>
