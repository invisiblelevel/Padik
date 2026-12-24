<script lang="ts">
  import BrandMark from './BrandMark.svelte';
  import Icon from './Icon.svelte';
  import { app } from '../state.svelte';
  import { avatarTone, displayPlayerName, initials, plural } from '../format';
  import type { BotDifficulty } from '../types';
  import { playSound } from '../sound';

  const ru = {
    leave: 'Выйти', soundOn: 'Выключить звук', soundOff: 'Включить звук', settings: 'Настройки', room: 'Стол',
    kickerOffline: 'С ботами · офлайн', kickerHost: 'Ты хозяин · по сети', kickerGuest: 'Гость · по сети',
    headingWait: 'Ждём хозяина', headingDurak: 'Дурак за столом', headingPoker: 'Холдем за столом',
    subWait: 'Ты уже в лобби. Хозяин добавит ботов, позовёт своих — и раздача начнётся.',
    subDurak: 'Классика подъезда: козырь, перевод, «бито». Собирай состав и раздавай.',
    subPoker: 'Техасский холдем без лимитов: блайнды, торги, вскрытие. Собирай состав и начинай.',
    seatsKicker: 'Состав', seatsTitle: 'За столом', seatsCount: (a: number, b: number) => `${a} / ${b} ${plural(b, ['место', 'места', 'мест'])}`,
    you: 'ты', hostCrownAria: 'Хозяин стола', botWord: 'бот', hostRole: 'хозяин стола', online: 'на связи', offline: 'не в сети',
    freeSeat: 'Свободное место', freeHintHost: 'добавь бота или позови гостя', freeHintGuest: 'ждём компанию', rulesAria: 'Правила стола',
    agreements: 'Договорённости', deckCards: (n: number) => `${n} карт`, transferOn: 'переводной', transferOff: 'без перевода',
    stackAmount: (s: string) => `стек ${s}`, blindsAmount: (a: number, b: number) => `блайнды ${a}/${b}`, luckChip: (n: number) => `фарт ${n}%`,
    networkKicker: 'Подключай своих', networkTitle: 'Адрес стола', networkLive: 'открыт',
    noNetworkWarning: 'Не видно Wi-Fi сети. Подключись к Wi-Fi или раздай точку доступа и открой стол заново.',
    copyAria: 'Скопировать адрес стола', copied: 'Готово', copy: 'Копировать', otherAddress: 'Другой сетевой адрес', otherAddressAria: 'Выбрать сетевой адрес',
    networkHelp: 'Друзья: «По сети» → «Подключиться» → ввести адрес. Один Wi-Fi или точка доступа на всех.',
    opponentsKicker: 'Соперники', inviteBot: 'Позвать бота', adaptiveAria: 'Адаптивные боты', adaptiveTitle: 'Адаптивные боты подстраивают риск под раздачу и соперников',
    adaptiveLead: 'Адаптивные', adaptiveTail: ' — подстраивают риск под раздачу и твой стиль',
    addBotAria: (name: string, tag: string) => `Добавить бота: ${name}, ${tag}`,
    roomFullNote: 'Мест за столом больше нет. Можно начинать.', roomNote: 'Бот занимает свободное место. Уровень можно смешивать за одним столом.',
    readyAll: 'Все на месте', readyWait: 'Ждём соперника', canStart: 'можно начинать', needOpponent: 'добавь хотя бы одного бота или гостя', busy: 'Собираем…',
    startDurak: 'Раздать карты', startPoker: 'Начать игру', hostNote: 'Гости увидят раздачу автоматически. Игра пойдёт, пока стол открыт.', localNote: 'После раздачи боты играют сами — твой ход всегда подсвечен.',
    waitingKicker: 'Лобби', waitingTitle: 'Хозяин собирает стол',
    waitingP: (host: string, action: string) => `${host} нажмёт «${action}» — и ты окажешься за столом. Состав и настройки обновляются сами.`,
    waitingNoHost: 'Хозяин скоро начнёт раздачу. Состав и настройки обновляются сами.',
    guestTip: 'Держи приложение открытым. Если связь прервётся, оно само попробует вернуться за стол.',
    closeTable: 'Закрыть стол', leaveLobby: 'Выйти из лобби', atTable: (a: number, b: number) => `${a} / ${b} за столом`,
    leaveKicker: 'Покинуть лобби', leaveTitleHost: 'Закрыть стол?', leaveTitleGuest: 'Выйти из-за стола?',
    leaveCopyHost: 'Все гости отключатся, а стол закроется. Состав и настройки не сохранятся.',
    leaveCopyGuest: 'Ты вернёшься в меню. Хозяин сможет начать игру и без тебя, но место освободится.',
    leaveCopyOffline: 'Стол будет распущен. Позывной и настройки звука останутся с тобой.', stay: 'Остаться', leaveBtn: 'Выйти', close: 'Закрыть',
    copyFailed: 'Не получилось скопировать. Перепиши адрес вручную.',
    botNames: ['Васян', 'Серёга', 'Мастер'], botTags: ['Новичок', 'Опытный', 'Мастер'],
    botDesc: [
      'Играет по настроению. Может зевнуть, может поймать кураж.',
      'Считает карты, соблюдает банк и наказывает за жадность.',
      'Холодный расчёт, давление и редкие блефы. Опасный тип.',
    ],
  };
  const en = {
    leave: 'Leave', soundOn: 'Turn sound off', soundOff: 'Turn sound on', settings: 'Settings', room: 'Table',
    kickerOffline: 'With bots · offline', kickerHost: 'You are the host · LAN', kickerGuest: 'Guest · LAN',
    headingWait: 'Waiting for the host', headingDurak: 'Durak at the table', headingPoker: 'Hold’em at the table',
    subWait: 'You are in the lobby. The host will add bots, call their people — and the deal begins.',
    subDurak: 'A stairwell classic: trumps, passing on, “done”. Gather the crew and deal.',
    subPoker: 'No-limit Texas Hold’em: blinds, betting, showdown. Gather the crew and start.',
    seatsKicker: 'Line-up', seatsTitle: 'At the table', seatsCount: (a: number, b: number) => `${a} / ${b} seat${b === 1 ? '' : 's'}`,
    you: 'you', hostCrownAria: 'Table host', botWord: 'bot', hostRole: 'table host', online: 'online', offline: 'offline',
    freeSeat: 'Free seat', freeHintHost: 'add a bot or invite a guest', freeHintGuest: 'waiting for company', rulesAria: 'Table rules',
    agreements: 'House rules', deckCards: (n: number) => `${n} cards`, transferOn: 'passing on', transferOff: 'no passing on',
    stackAmount: (s: string) => `stack ${s}`, blindsAmount: (a: number, b: number) => `blinds ${a}/${b}`, luckChip: (n: number) => `luck ${n}%`,
    networkKicker: 'Bring your crew', networkTitle: 'Table address', networkLive: 'open',
    noNetworkWarning: 'No Wi‑Fi network found. Connect to Wi‑Fi or share a hotspot and open the table again.',
    copyAria: 'Copy table address', copied: 'Copied', copy: 'Copy', otherAddress: 'Another network address', otherAddressAria: 'Choose network address',
    networkHelp: 'Friends: “Play by network” → “Join a table” → enter the address. Same Wi‑Fi or hotspot for everyone.',
    opponentsKicker: 'Rivals', inviteBot: 'Invite a bot', adaptiveAria: 'Adaptive bots', adaptiveTitle: 'Adaptive bots adjust their risk to the hand and their rivals',
    adaptiveLead: 'Adaptive', adaptiveTail: ' — adjust their risk to the hand and your style',
    addBotAria: (name: string, tag: string) => `Add bot: ${name}, ${tag}`,
    roomFullNote: 'No seats left at the table. You can start now.', roomNote: 'A bot takes a free seat. Mix difficulty levels at the same table.',
    readyAll: 'Everyone is here', readyWait: 'Waiting for a rival', canStart: 'ready to start', needOpponent: 'add at least one bot or guest', busy: 'Gathering…',
    startDurak: 'Deal the cards', startPoker: 'Start the game', hostNote: 'Guests see the deal automatically. The game runs while the table is open.', localNote: 'Bots play by themselves — your turn is always highlighted.',
    waitingKicker: 'Lobby', waitingTitle: 'The host is setting the table',
    waitingP: (host: string, action: string) => `${host} hits “${action}” — and you are at the table. The line-up and settings update automatically.`,
    waitingNoHost: 'The host will deal soon. The line-up and settings update automatically.',
    guestTip: 'Keep the app open. If the connection drops, it will try to return to the table on its own.',
    closeTable: 'Close the table', leaveLobby: 'Leave the lobby', atTable: (a: number, b: number) => `${a} / ${b} at the table`,
    leaveKicker: 'Leaving the lobby', leaveTitleHost: 'Close the table?', leaveTitleGuest: 'Leave the table?',
    leaveCopyHost: 'All guests will disconnect and the table will close. The line-up and settings will not be saved.',
    leaveCopyGuest: 'You will return to the menu. The host can start without you, and your seat will be freed.',
    leaveCopyOffline: 'The table will be dissolved. Your nickname and sound settings stay with you.', stay: 'Stay', leaveBtn: 'Leave', close: 'Close',
    copyFailed: 'Could not copy. Type the address manually.',
    botNames: ['Vasyan', 'Seryoga', 'Master'], botTags: ['Rookie', 'Seasoned', 'Master'],
    botDesc: [
      'Plays by mood. Might doze off, might catch a hot streak.',
      'Counts cards, respects the pot and punishes greed.',
      'Cold calculation, pressure and rare bluffs. A dangerous type.',
    ],
  };
  const S = $derived(app.language === 'ru' ? ru : en);
  function shownName(name: string) { return displayPlayerName(name, app.language); }
  function fmt(value: number) { return new Intl.NumberFormat(app.language === 'ru' ? 'ru-RU' : 'en-US').format(value); }

  let adaptive = $state(true);
  let addressIndex = $state(0);
  let copied = $state(false);
  let leaveOpen = $state(false);
  let copyTimer: ReturnType<typeof setTimeout> | null = null;

  const snapshot = $derived(app.snapshot);
  const players = $derived(snapshot?.players ?? []);
  const maxPlayers = $derived(snapshot?.mode === 'durak' ? (snapshot?.config.durakRules?.maxPlayers ?? 4) : (snapshot?.config.pokerRules?.maxPlayers ?? 4));
  const roomFull = $derived(players.length >= maxPlayers);
  const isHost = $derived(app.isHost());
  const canStart = $derived(players.length >= 2 && !app.busy);
  const mode = $derived(snapshot?.mode ?? 'durak');
  const luck = $derived(snapshot?.config.luckPercent ?? 7);
  const durakRules = $derived(snapshot?.config.durakRules ?? null);
  const pokerRules = $derived(snapshot?.config.pokerRules ?? null);
  const hostPlayer = $derived(players.find((p) => p.id === 'host') ?? players[0] ?? null);
  const selectedAddress = $derived.by(() => {
    const info = app.lanInfo;
    if (!info) return '';
    const host = info.addresses[addressIndex] ?? info.primaryAddress;
    return `${host}:${info.port}`;
  });
  const noNetwork = $derived(app.lanInfo?.primaryAddress === '127.0.0.1');

  const bots = $derived<{ difficulty: BotDifficulty; name: string; tag: string; marks: string; description: string; tone: string }[]>([
    { difficulty: 'easy', name: S.botNames[0], tag: S.botTags[0], marks: 'I', description: S.botDesc[0], tone: 'sage' },
    { difficulty: 'medium', name: S.botNames[1], tag: S.botTags[1], marks: 'II', description: S.botDesc[1], tone: 'amber' },
    { difficulty: 'hard', name: S.botNames[2], tag: S.botTags[2], marks: 'III', description: S.botDesc[2], tone: 'red' },
  ]);
  const kindLabel = $derived(app.kind === 'offline' ? S.kickerOffline : app.kind === 'lan_host' ? S.kickerHost : S.kickerGuest);
  const heading = $derived(app.kind === 'lan_client' ? S.headingWait : mode === 'durak' ? S.headingDurak : S.headingPoker);
  const subheading = $derived(app.kind === 'lan_client' ? S.subWait : mode === 'durak' ? S.subDurak : S.subPoker);
  const startLabel = $derived(mode === 'durak' ? S.startDurak : S.startPoker);

  async function copyAddress() {
    if (!selectedAddress) return;
    let ok = false;
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(selectedAddress);
        ok = true;
      }
    } catch {
      ok = false;
    }
    if (!ok) {
      try {
        const area = document.createElement('textarea');
        area.value = selectedAddress;
        area.style.position = 'fixed';
        area.style.opacity = '0';
        document.body.appendChild(area);
        area.select();
        ok = document.execCommand('copy');
        area.remove();
      } catch {
        ok = false;
      }
    }
    if (ok) {
      copied = true;
      playSound('click');
      if (copyTimer) clearTimeout(copyTimer);
      copyTimer = setTimeout(() => (copied = false), 1800);
    } else {
      app.showToast(S.copyFailed, 'error');
    }
  }
  async function addBot(difficulty: BotDifficulty) {
    if (roomFull || app.busy) return;
    playSound('select');
    await app.addBot(difficulty, adaptive);
  }
  async function startGame() {
    if (!canStart) return;
    playSound('click');
    await app.startGame();
  }
  async function confirmLeave() {
    leaveOpen = false;
    await app.leaveSession();
  }
  function seatNumber(index: number) { return String(index + 1).padStart(2, '0'); }
  function onAddressChange(event: Event) { addressIndex = Number((event.currentTarget as HTMLSelectElement).value) || 0; }
</script>

<svelte:window onkeydown={(event) => { if (event.key === 'Escape' && leaveOpen) leaveOpen = false; }} />

<section class="lobby-screen">
  <div class="lobby-atmosphere" aria-hidden="true"></div>

  <header class="lobby-top">
    <button class="btn btn-ghost btn-sm" type="button" onclick={() => (leaveOpen = true)} disabled={app.busy}>
      <Icon name="arrow-left" size={18} /><span>{S.leave}</span>
    </button>
    <div class="lobby-brand"><BrandMark compact /></div>
    <div class="top-right">
      <span class="room-code">{S.room} #{snapshot?.roomId ?? '……'}</span>
      <button class="btn btn-icon btn-ghost sound-btn" type="button" onclick={() => app.openSettings()} aria-label={S.settings} title={S.settings}>
        <Icon name="settings" size={19} />
      </button>
      <button class="btn btn-icon btn-ghost sound-btn" type="button" onclick={() => app.toggleSound()} aria-label={app.soundOn ? S.soundOn : S.soundOff}>
        <Icon name={app.soundOn ? 'volume' : 'volume-off'} size={19} />
      </button>
    </div>
  </header>

  <main class="lobby-main">
    <div class="lobby-heading">
      <div class="eyebrow">{kindLabel}</div>
      <h1>{heading}</h1>
      <p>{subheading}</p>
    </div>

    <div class="lobby-grid">
      <div class="lobby-left">
        <section class="seats-panel glass-panel">
          <div class="panel-head">
            <div><span class="panel-kicker">{S.seatsKicker}</span><h2>{S.seatsTitle}</h2></div>
            <span class="seat-count"><b>{players.length}</b> / {maxPlayers} {plural(maxPlayers, app.language === 'ru' ? ['место', 'места', 'мест'] : ['seat', 'seats', 'seats'])}</span>
          </div>
          <div class="seats-grid">
            {#each Array(maxPlayers) as _, index}
              {@const player = players[index]}
              {#if player}
                <article class="seat-card" class:me={player.id === app.selfId} class:host={player.id === 'host'} class:offline={!player.connected}>
                  <div class="seat-avatar tone-{avatarTone(player.id)}">
                    {initials(shownName(player.name))}
                    {#if player.id === 'host'}<span class="host-crown" aria-label={S.hostCrownAria}><Icon name="crown" size={13} /></span>{/if}
                  </div>
                  <div class="seat-copy">
                    <div class="seat-name-row">
                      <strong>{shownName(player.name)}</strong>
                      {#if player.id === app.selfId}<span class="you-tag">{S.you}</span>{/if}
                    </div>
                    <div class="seat-role">
                      {#if player.isBot}
                        <span class="role-tag bot"><Icon name="bolt" size={12} /> {shownName(player.name)} · {S.botWord}</span>
                      {:else if player.id === 'host'}
                        <span class="role-tag host"><Icon name="crown" size={12} /> {S.hostRole}</span>
                      {:else}
                        <span class="role-tag guest"><Icon name="wifi" size={12} /> {player.connected ? S.online : S.offline}</span>
                      {/if}
                    </div>
                  </div>
                  <span class="seat-online" class:away={!player.connected} aria-hidden="true"></span>
                </article>
              {:else}
                <article class="seat-card empty">
                  <div class="empty-seat-icon"><Icon name="plus" size={18} /></div>
                  <div class="seat-copy"><strong>{S.freeSeat}</strong><span>{isHost ? S.freeHintHost : S.freeHintGuest}</span></div>
                  <span class="seat-number">{seatNumber(index)}</span>
                </article>
              {/if}
            {/each}
          </div>
        </section>

        <section class="rules-strip glass-panel" aria-label={S.rulesAria}>
          <div class="rules-mode-icon">{#if mode === 'durak'}<span class="suit-icon red">♥</span>{:else}<span class="suit-icon dark">♠</span>{/if}</div>
          <div class="rules-strip-copy">
            <span class="panel-kicker">{S.agreements}</span>
            <div class="rule-chips">
              {#if mode === 'durak' && durakRules}
                <span><Icon name="deck" size={14} /> {S.deckCards(durakRules.deckSize)}</span>
                <span><Icon name="refresh" size={14} /> {durakRules.transferable ? S.transferOn : S.transferOff}</span>
              {:else if pokerRules}
                <span><Icon name="cards" size={14} /> {S.stackAmount(fmt(pokerRules.startingStack))}</span>
                <span><Icon name="chip" size={14} /> {S.blindsAmount(pokerRules.smallBlind, pokerRules.smallBlind * 2)}</span>
              {/if}
              <span class="luck-chip"><Icon name="sparkles" size={14} /> {S.luckChip(luck)}</span>
            </div>
          </div>
        </section>
      </div>

      <div class="lobby-right">
        {#if app.kind === 'lan_host' && app.lanInfo}
          <section class="network-panel glass-panel">
            <div class="network-head">
              <div class="network-icon"><Icon name="wifi" size={21} /></div>
              <div><span class="panel-kicker">{S.networkKicker}</span><h2>{S.networkTitle}</h2></div>
              <span class="network-live"><i></i>{S.networkLive}</span>
            </div>
            {#if noNetwork}
              <p class="network-warning"><Icon name="info" size={16} /> {S.noNetworkWarning}</p>
            {:else}
              <div class="address-box">
                <code>{selectedAddress}</code>
                <button class="btn btn-sm copy-btn" class:copied type="button" onclick={copyAddress} aria-label={S.copyAria}>
                  <Icon name={copied ? 'check' : 'copy'} size={17} /> {copied ? S.copied : S.copy}
                </button>
              </div>
              {#if app.lanInfo.addresses.length > 1}
                <label class="other-address">
                  <span>{S.otherAddress}</span>
                  <select value={addressIndex} onchange={onAddressChange} aria-label={S.otherAddressAria}>
                    {#each app.lanInfo.addresses as address, index}<option value={index}>{address}:{app.lanInfo.port}</option>{/each}
                  </select>
                </label>
              {/if}
              <p class="network-help"><Icon name="users" size={15} /> {S.networkHelp}</p>
            {/if}
          </section>
        {/if}

        {#if isHost}
          <section class="bot-panel glass-panel">
            <div class="panel-head compact-head">
              <div><span class="panel-kicker">{S.opponentsKicker}</span><h2>{S.inviteBot}</h2></div>
              <button class="switch adaptive-switch" class:on={adaptive} type="button" role="switch" aria-checked={adaptive} aria-label={S.adaptiveAria} title={S.adaptiveTitle} onclick={() => { adaptive = !adaptive; playSound('select'); }}><span></span></button>
            </div>
            <button class="adaptive-row" type="button" onclick={() => { adaptive = !adaptive; playSound('select'); }} aria-pressed={adaptive}>
              <span><b>{S.adaptiveLead}</b>{S.adaptiveTail}</span>
            </button>
            <div class="bot-grid">
              {#each bots as bot}
                <button class="bot-card tone-{bot.tone}" type="button" onclick={() => addBot(bot.difficulty)} disabled={roomFull || app.busy} aria-label={S.addBotAria(bot.name, bot.tag)}>
                  <span class="bot-avatar"><span>{bot.name.slice(0, 1)}</span><i>{bot.marks}</i></span>
                  <span class="bot-info"><span class="bot-name">{bot.name}</span><span class="bot-tag">{bot.tag}</span><span class="bot-desc">{bot.description}</span></span>
                  <span class="bot-add"><Icon name="plus" size={17} /></span>
                </button>
              {/each}
            </div>
            <p class="panel-note"><Icon name="info" size={14} /> {roomFull ? S.roomFullNote : S.roomNote}</p>
          </section>

          <section class="start-panel glass-panel">
            <div class="ready-line">
              <div class="ready-avatars" aria-hidden="true">
                {#each players.slice(0, 5) as player}<span class="mini-avatar tone-{avatarTone(player.id)}">{initials(shownName(player.name))}</span>{/each}
                {#if players.length === 0}<span class="mini-avatar">?</span>{/if}
              </div>
              <div class="ready-copy">
                <strong>{players.length >= 2 ? S.readyAll : S.readyWait}</strong>
                <span>{players.length >= 2 ? S.canStart : S.needOpponent}</span>
              </div>
            </div>
            <button class="btn btn-primary btn-xl btn-block start-btn" type="button" onclick={startGame} disabled={!canStart}>
              {#if app.busy}<span class="spinner"></span> {S.busy}
              {:else}<Icon name={mode === 'durak' ? 'cards' : 'play'} size={22} /> {startLabel} <Icon name="arrow-right" size={20} />{/if}
            </button>
            <p class="start-note">{app.kind === 'lan_host' ? S.hostNote : S.localNote}</p>
          </section>
        {:else}
          <section class="waiting-panel glass-panel">
            <span class="waiting-ring"><i></i><i></i><Icon name="clock" size={29} /></span>
            <span class="panel-kicker">{S.waitingKicker}</span>
            <h2>{S.waitingTitle}</h2>
            <p>{hostPlayer ? S.waitingP(shownName(hostPlayer.name), startLabel) : S.waitingNoHost}</p>
            <div class="waiting-dots" aria-hidden="true"><i></i><i></i><i></i></div>
          </section>
          <section class="guest-tip glass-panel">
            <div class="guest-tip-icon"><Icon name="wifi" size={18} /></div>
            <p>{S.guestTip}</p>
          </section>
        {/if}

        <button class="btn btn-ghost btn-sm leave-link" type="button" onclick={() => (leaveOpen = true)} disabled={app.busy}>
          <Icon name="logout" size={16} /> {isHost ? S.closeTable : S.leaveLobby}
        </button>
      </div>
    </div>
  </main>

  {#if isHost}
    <div class="mobile-start-dock">
      <div class="dock-ready">
        <strong>{players.length >= 2 ? S.readyAll : S.readyWait}</strong>
        <small>{S.atTable(players.length, maxPlayers)}</small>
      </div>
      <button class="btn btn-primary start-btn" type="button" onclick={startGame} disabled={!canStart}>
        {#if app.busy}<span class="spinner"></span> {S.busy}
        {:else}<Icon name={mode === 'durak' ? 'cards' : 'play'} size={20} /> {startLabel}{/if}
      </button>
    </div>
  {/if}

  {#if leaveOpen}
    <div class="overlay" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) leaveOpen = false; }}>
      <div class="modal-card leave-modal" role="dialog" aria-modal="true" aria-labelledby="leave-title">
        <div class="modal-head">
          <div><div class="eyebrow">{S.leaveKicker}</div><h2 class="modal-title" id="leave-title">{app.kind === 'lan_host' ? S.leaveTitleHost : S.leaveTitleGuest}</h2></div>
          <button class="modal-close" type="button" onclick={() => (leaveOpen = false)} aria-label={S.close}><Icon name="close" size={19} /></button>
        </div>
        <p class="leave-copy">{app.kind === 'lan_host' ? S.leaveCopyHost : app.kind === 'lan_client' ? S.leaveCopyGuest : S.leaveCopyOffline}</p>
        <div class="leave-actions">
          <button class="btn btn-ghost" type="button" onclick={() => (leaveOpen = false)}>{S.stay}</button>
          <button class="btn btn-danger" type="button" onclick={confirmLeave}><Icon name="logout" size={17} /> {app.kind === 'lan_host' ? S.closeTable : S.leaveBtn}</button>
        </div>
      </div>
    </div>
  {/if}
</section>

<style>
  .lobby-screen {
    position: relative;
    height: 100dvh;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background:
      radial-gradient(ellipse at 48% -8%, rgba(231, 165, 77, 0.14), transparent 46%),
      radial-gradient(ellipse at 106% 76%, rgba(45, 88, 67, 0.31), transparent 42%),
      linear-gradient(158deg, #131914 0%, #0a0e0c 55%, #070a08 100%);
    isolation: isolate;
  }
  .lobby-atmosphere {
    position: absolute;
    inset: 0;
    z-index: -1;
    pointer-events: none;
    background:
      repeating-linear-gradient(0deg, transparent 0 3px, rgba(255, 231, 187, 0.014) 3px 4px),
      radial-gradient(ellipse at 73% 38%, rgba(52, 91, 70, 0.12), transparent 42%);
  }
  .lobby-top {
    position: relative;
    flex: 0 0 auto;
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: calc(17px + var(--safe-top)) calc(30px + var(--safe-right)) 9px calc(30px + var(--safe-left));
    background: linear-gradient(180deg, rgba(9, 13, 11, 0.86) 0%, rgba(9, 13, 11, 0.3) 72%, transparent 100%);
    backdrop-filter: blur(6px);
    -webkit-backdrop-filter: blur(6px);
  }
  .lobby-top > .btn { color: var(--cream-soft); gap: 5px; padding-left: 8px; }
  .lobby-brand { opacity: 0.86; }
  .top-right { display: flex; align-items: center; gap: 10px; }
  .room-code {
    padding: 6px 11px;
    border: 1px solid var(--line);
    border-radius: 99px;
    background: rgba(7, 11, 9, 0.4);
    color: var(--cream-soft);
    font-family: var(--font-label);
    font-size: 11px;
    font-weight: 500;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .sound-btn { width: 40px; height: 40px; background: transparent; color: var(--cream-soft); }

  .lobby-main {
    position: relative;
    flex: 1 1 auto;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    scrollbar-width: thin;
    scrollbar-color: rgba(231, 165, 77, 0.46) transparent;
    width: min(1100px, 100%);
    margin: 0 auto;
    padding: 13px calc(28px + var(--safe-right)) 42px calc(28px + var(--safe-left));
  }
  .lobby-main::-webkit-scrollbar { width: 10px; }
  .lobby-main::-webkit-scrollbar-track { background: transparent; }
  .lobby-main::-webkit-scrollbar-thumb {
    border: 3px solid transparent;
    border-radius: 99px;
    background: rgba(231, 165, 77, 0.46);
    background-clip: padding-box;
  }
  .lobby-main::-webkit-scrollbar-thumb:hover { background: rgba(255, 203, 130, 0.7); background-clip: padding-box; }
  .lobby-heading { margin: 4px 0 19px; animation: fade-up 0.5s cubic-bezier(0.2, 0.75, 0.2, 1) both; }
  .lobby-heading h1 {
    margin-top: 8px;
    font-family: var(--font-display);
    font-size: clamp(34px, 4.5vw, 48px);
    font-weight: 400;
    line-height: 1.04;
    color: #f7ead5;
    text-shadow: 0 4px 24px rgba(0, 0, 0, 0.34);
  }
  .lobby-heading p { max-width: 650px; margin-top: 8px; color: var(--muted); font-size: 13.5px; line-height: 1.55; }

  .lobby-grid {
    display: grid;
    grid-template-columns: minmax(0, 1.05fr) minmax(0, 0.95fr);
    gap: 17px;
    align-items: start;
  }
  .lobby-left, .lobby-right { display: flex; flex-direction: column; gap: 13px; min-width: 0; }

  .seats-panel { padding: 19px 19px 17px; animation: fade-up 0.5s cubic-bezier(0.2, 0.75, 0.2, 1) both; animation-delay: 0.04s; }
  .panel-head { display: flex; align-items: flex-end; justify-content: space-between; gap: 12px; margin-bottom: 13px; }
  .compact-head { align-items: center; margin-bottom: 6px; }
  .panel-kicker {
    display: block;
    margin-bottom: 2px;
    color: var(--amber);
    font-family: var(--font-label);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.18em;
    text-transform: uppercase;
  }
  .panel-head h2, .network-head h2 {
    font-family: var(--font-display);
    font-size: 22px;
    font-weight: 400;
    line-height: 1.12;
    color: #f4e8d4;
  }
  .seat-count {
    color: var(--faint);
    font-family: var(--font-label);
    font-size: 11px;
    font-weight: 500;
    letter-spacing: 0.070em;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .seat-count b { color: var(--amber-light); font-size: 14px; font-weight: 600; }

  .seats-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; }
  .seat-card {
    position: relative;
    display: flex;
    align-items: center;
    gap: 11px;
    min-width: 0;
    min-height: 66px;
    padding: 9px 11px;
    border: 1px solid rgba(244, 223, 189, 0.1);
    border-radius: 11px;
    background:
      linear-gradient(125deg, rgba(255, 255, 255, 0.035), transparent 48%),
      rgba(6, 10, 8, 0.34);
    overflow: hidden;
    transition: border-color 0.18s ease, background 0.18s ease;
    animation: fade-up 0.38s cubic-bezier(0.2, 0.75, 0.2, 1) both;
  }
  .seat-card.me {
    border-color: rgba(231, 165, 77, 0.35);
    background:
      linear-gradient(125deg, rgba(231, 165, 77, 0.11), transparent 55%),
      rgba(14, 18, 14, 0.5);
  }
  .seat-card.offline { opacity: 0.65; }
  .seat-card.empty {
    border-style: dashed;
    border-color: rgba(244, 223, 189, 0.13);
    background: rgba(6, 10, 8, 0.16);
    color: var(--faint);
  }
  .seat-avatar {
    position: relative;
    flex: 0 0 auto;
    width: 42px;
    height: 42px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    border: 1px solid rgba(244, 223, 189, 0.26);
    color: #fff1d5;
    font-family: var(--font-display);
    font-size: 13px;
    letter-spacing: 0.02em;
    box-shadow: inset 0 2px 5px rgba(255, 255, 255, 0.11), 0 4px 10px rgba(0, 0, 0, 0.3);
  }
  .tone-0 { background: linear-gradient(145deg, #7f6841, #473720); }
  .tone-1 { background: linear-gradient(145deg, #3f6a56, #1d382c); }
  .tone-2 { background: linear-gradient(145deg, #7a4c39, #402a22); }
  .tone-3 { background: linear-gradient(145deg, #4f5f77, #273343); }
  .tone-4 { background: linear-gradient(145deg, #665372, #352b3e); }
  .host-crown {
    position: absolute;
    right: -4px;
    bottom: -3px;
    width: 21px;
    height: 21px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: #e4a14a;
    border: 2px solid #141912;
    color: #23170a;
    box-shadow: 0 2px 5px rgba(0, 0, 0, 0.35);
  }
  .seat-copy { display: flex; flex-direction: column; gap: 4px; min-width: 0; flex: 1; }
  .seat-name-row { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .seat-name-row strong {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 13px;
    font-weight: 650;
    color: var(--cream);
    line-height: 1.2;
  }
  .you-tag {
    flex: 0 0 auto;
    padding: 2px 5px;
    border-radius: 4px;
    background: rgba(231, 165, 77, 0.18);
    color: var(--amber-light);
    font-family: var(--font-label);
    font-size: 8.5px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  .seat-role { display: flex; align-items: center; flex-wrap: wrap; gap: 4px 6px; }
  .role-tag {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--faint);
    font-family: var(--font-label);
    font-size: 9.5px;
    font-weight: 500;
    letter-spacing: 0.055em;
    line-height: 1.2;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .role-tag.host { color: #d4b37b; }
  .role-tag.bot { color: #b4c7b8; }
  .role-tag.guest { color: #a5b7bf; }
  .sub-role { display: none; }
  .seat-online {
    position: absolute;
    right: 11px;
    top: 11px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #8ec299;
    box-shadow: 0 0 8px rgba(142, 194, 153, 0.55);
  }
  .seat-online.away { background: #a49b8a; box-shadow: none; }
  .seat-card.empty .seat-copy { gap: 2px; }
  .seat-card.empty strong {
    color: #918b7e;
    font-family: var(--font-body);
    font-size: 12px;
    font-weight: 600;
  }
  .seat-card.empty .seat-copy span { color: #6f6a5f; font-size: 10.5px; }
  .empty-seat-icon {
    flex: 0 0 auto;
    width: 42px;
    height: 42px;
    display: grid;
    place-items: center;
    border: 1px dashed rgba(244, 223, 189, 0.15);
    border-radius: 50%;
    color: #807a6d;
  }
  .seat-number {
    position: absolute;
    right: 10px;
    bottom: 8px;
    color: #575247;
    font-family: var(--font-label);
    font-size: 9px;
    letter-spacing: 0.1em;
  }

  .rules-strip { display: flex; align-items: center; gap: 12px; padding: 11px 15px; }
  .rules-mode-icon {
    flex: 0 0 auto;
    width: 39px;
    height: 39px;
    display: grid;
    place-items: center;
    border: 1px solid rgba(244, 223, 189, 0.18);
    border-radius: 9px;
    background: linear-gradient(145deg, #f8eedb, #d9c6a5);
    box-shadow: 0 4px 10px rgba(0, 0, 0, 0.35);
    transform: rotate(-4deg);
  }
  .suit-icon { font-family: Georgia, 'Times New Roman', serif; font-size: 23px; line-height: 1; }
  .suit-icon.red { color: #b52f2b; }
  .suit-icon.dark { color: #181c19; }
  .rules-strip-copy { min-width: 0; }
  .rule-chips { display: flex; flex-wrap: wrap; gap: 5px 13px; margin-top: 3px; color: #b6ad9c; font-family: var(--font-label); font-size: 10.5px; font-weight: 500; letter-spacing: 0.05em; text-transform: uppercase; }
  .rule-chips span { display: inline-flex; align-items: center; gap: 5px; white-space: nowrap; }
  .rule-chips :global(svg) { color: var(--amber); opacity: 0.8; }
  .rule-chips .luck-chip { color: var(--amber-light); }

  .network-panel { padding: 15px 16px 13px; border-color: rgba(231, 165, 77, 0.24); animation: fade-up 0.5s cubic-bezier(0.2, 0.75, 0.2, 1) both; animation-delay: 0.07s; }
  .network-head { display: flex; align-items: center; gap: 10px; margin-bottom: 10px; }
  .network-head > div:nth-child(2) { min-width: 0; flex: 1; }
  .network-icon {
    flex: 0 0 auto;
    width: 38px;
    height: 38px;
    display: grid;
    place-items: center;
    border: 1px solid rgba(231, 165, 77, 0.25);
    border-radius: 10px;
    background: rgba(231, 165, 77, 0.09);
    color: var(--amber-light);
  }
  .network-head h2 { font-size: 21px; }
  .network-live {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    color: #a6c5a8;
    font-family: var(--font-label);
    font-size: 9.5px;
    font-weight: 500;
    letter-spacing: 0.07em;
    text-transform: uppercase;
    white-space: nowrap;
  }
  .network-live i { width: 5px; height: 5px; border-radius: 50%; background: #9fc7a3; box-shadow: 0 0 7px rgba(159, 199, 163, 0.65); }
  .address-box {
    display: flex;
    align-items: stretch;
    gap: 6px;
    padding: 5px;
    border: 1px solid rgba(244, 223, 189, 0.14);
    border-radius: 10px;
    background: rgba(3, 7, 5, 0.52);
  }
  .address-box code {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    padding: 0 9px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: #ffe2b0;
    font-family: 'Manrope Variable', Consolas, monospace;
    font-size: 17px;
    font-weight: 650;
    letter-spacing: 0.025em;
  }
  .copy-btn { flex: 0 0 auto; min-height: 39px; padding: 0 11px; font-size: 11px; letter-spacing: 0.04em; text-transform: none; border-color: rgba(244, 223, 189, 0.17); background: rgba(255, 255, 255, 0.05); }
  .copy-btn.copied { color: #b8dbbc; border-color: rgba(146, 197, 153, 0.35); background: rgba(43, 81, 55, 0.48); }
  .other-address { display: flex; align-items: center; justify-content: space-between; gap: 10px; margin-top: 7px; color: var(--faint); font-size: 10.5px; }
  .other-address select {
    max-width: 220px;
    height: 30px;
    padding: 0 8px;
    border: 1px solid var(--line);
    border-radius: 7px;
    outline: none;
    background: #121813;
    color: var(--cream-soft);
    font-size: 11px;
  }
  .network-help { display: flex; align-items: flex-start; gap: 6px; margin-top: 9px; color: #9e9789; font-size: 10.5px; line-height: 1.48; }
  .network-help :global(svg) { flex: 0 0 auto; margin-top: 1px; color: var(--amber); opacity: 0.8; }
  .network-warning { display: flex; align-items: flex-start; gap: 7px; padding: 10px; border: 1px solid rgba(225, 128, 93, 0.24); border-radius: 9px; background: rgba(89, 42, 28, 0.28); color: #f1bfa4; font-size: 11.5px; line-height: 1.48; }
  .network-warning :global(svg) { flex: 0 0 auto; margin-top: 1px; }

  .bot-panel { padding: 15px 16px 12px; animation: fade-up 0.5s cubic-bezier(0.2, 0.75, 0.2, 1) both; animation-delay: 0.1s; }
  .adaptive-switch { flex: 0 0 auto; }
  .adaptive-row {
    display: block;
    width: 100%;
    margin: 0 0 10px;
    padding: 0;
    border: 0;
    background: none;
    color: #a8a090;
    font-size: 11px;
    line-height: 1.4;
    text-align: left;
  }
  .adaptive-row b { color: var(--amber-light); font-weight: 650; }
  .adaptive-row:hover b { text-decoration: underline; text-underline-offset: 3px; }
  .bot-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 7px; }
  .bot-card {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 7px;
    min-width: 0;
    min-height: 137px;
    padding: 10px 9px 9px;
    border: 1px solid rgba(244, 223, 189, 0.12);
    border-radius: 10px;
    background:
      linear-gradient(140deg, rgba(255, 255, 255, 0.04), transparent 44%),
      rgba(6, 10, 8, 0.36);
    color: var(--cream-soft);
    text-align: left;
    transition: transform 0.17s cubic-bezier(0.2, 0.8, 0.2, 1), border-color 0.17s ease, background 0.17s ease, box-shadow 0.17s ease;
  }
  .bot-card:hover:not(:disabled) {
    transform: translateY(-3px);
    border-color: rgba(255, 207, 140, 0.45);
    background:
      linear-gradient(140deg, rgba(255, 213, 150, 0.08), transparent 48%),
      rgba(19, 25, 20, 0.72);
    box-shadow: 0 10px 20px rgba(0, 0, 0, 0.28);
  }
  .bot-card:active:not(:disabled) { transform: translateY(-1px) scale(0.985); }
  .bot-card:disabled { opacity: 0.36; cursor: not-allowed; }
  .bot-avatar {
    position: relative;
    flex: 0 0 auto;
    width: 34px;
    height: 34px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    border: 1px solid rgba(244, 223, 189, 0.24);
    color: #fff2d9;
    font-family: var(--font-display);
    font-size: 14px;
    box-shadow: inset 0 1px 3px rgba(255, 255, 255, 0.14);
  }
  .bot-card.tone-sage .bot-avatar { background: linear-gradient(145deg, #547d65, #2c4c3b); }
  .bot-card.tone-amber .bot-avatar { background: linear-gradient(145deg, #967040, #5a4023); }
  .bot-card.tone-red .bot-avatar { background: linear-gradient(145deg, #8a4c3e, #512a25); }
  .bot-avatar i {
    position: absolute;
    right: -4px;
    bottom: -3px;
    min-width: 17px;
    padding: 1px 3px;
    border: 1.5px solid #131912;
    border-radius: 99px;
    background: #ddb16e;
    color: #22170c;
    font-family: var(--font-label);
    font-size: 7px;
    font-weight: 700;
    font-style: normal;
    line-height: 1.25;
    text-align: center;
    letter-spacing: 0;
  }
  .bot-card.tone-red .bot-avatar i { background: #cf9a72; }
  .bot-info { display: flex; flex-direction: column; gap: 2px; min-width: 0; width: 100%; }
  .bot-name { font-family: var(--font-label); font-size: 15px; font-weight: 600; color: var(--cream); letter-spacing: 0.025em; line-height: 1.15; }
  .bot-tag { color: var(--amber); font-family: var(--font-label); font-size: 8.5px; font-weight: 500; letter-spacing: 0.11em; text-transform: uppercase; }
  .bot-desc { margin-top: 3px; color: #9d978a; font-size: 9.5px; line-height: 1.4; }
  .bot-add {
    position: absolute;
    top: 9px;
    right: 8px;
    width: 23px;
    height: 23px;
    display: grid;
    place-items: center;
    border: 1px solid rgba(244, 223, 189, 0.14);
    border-radius: 50%;
    color: var(--amber-light);
    background: rgba(5, 9, 7, 0.45);
    transition: background 0.17s ease, border-color 0.17s ease;
  }
  .bot-card:hover:not(:disabled) .bot-add { background: var(--amber); color: #211609; border-color: #ffd89d; }
  .panel-note { display: flex; align-items: flex-start; gap: 5px; margin-top: 9px; color: var(--faint); font-size: 10px; line-height: 1.42; }
  .panel-note :global(svg) { flex: 0 0 auto; margin-top: 1px; color: var(--amber); opacity: 0.75; }

  .start-panel { padding: 13px 15px 12px; border-color: rgba(231, 165, 77, 0.25); animation: fade-up 0.5s cubic-bezier(0.2, 0.75, 0.2, 1) both; animation-delay: 0.13s; }
  .ready-line { display: flex; align-items: center; gap: 10px; margin-bottom: 10px; }
  .ready-avatars { display: flex; flex: 0 0 auto; }
  .mini-avatar {
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    margin-left: -7px;
    border: 2px solid #171d18;
    border-radius: 50%;
    color: #fff0d5;
    font-family: var(--font-label);
    font-size: 8.5px;
    font-weight: 600;
    background: #345341;
  }
  .mini-avatar:first-child { margin-left: 0; }
  .ready-copy { display: flex; flex-direction: column; gap: 1px; line-height: 1.25; }
  .ready-copy strong { font-family: var(--font-label); font-size: 12.5px; font-weight: 600; letter-spacing: 0.055em; text-transform: uppercase; color: var(--cream-soft); }
  .ready-copy span { color: var(--faint); font-size: 10px; }
  .start-btn { min-height: 55px; font-size: 15px; letter-spacing: 0.075em; justify-content: center; gap: 10px; }
  .start-note { margin-top: 8px; color: var(--faint); font-size: 10px; line-height: 1.45; text-align: center; }

  .waiting-panel { padding: 28px 23px 24px; text-align: center; display: flex; flex-direction: column; align-items: center; animation: fade-up 0.5s cubic-bezier(0.2, 0.75, 0.2, 1) both; animation-delay: 0.06s; }
  .waiting-ring {
    position: relative;
    width: 78px;
    height: 78px;
    display: grid;
    place-items: center;
    margin-bottom: 16px;
    border: 1px solid rgba(231, 165, 77, 0.26);
    border-radius: 50%;
    background: radial-gradient(circle at 36% 28%, rgba(65, 104, 82, 0.7), rgba(16, 34, 25, 0.8));
    color: var(--amber-light);
  }
  .waiting-ring i {
    position: absolute;
    inset: -9px;
    border: 1px solid rgba(255, 206, 134, 0.22);
    border-radius: 50%;
    animation: ring-breathe 2.8s ease-in-out infinite;
  }
  .waiting-ring i:nth-child(2) { inset: -19px; opacity: 0.45; animation-delay: 0.45s; }
  .waiting-panel h2 { font-family: var(--font-display); font-size: 25px; font-weight: 400; line-height: 1.15; color: #f5e8d4; }
  .waiting-panel p { max-width: 350px; margin-top: 9px; color: var(--muted); font-size: 12.5px; line-height: 1.6; }
  .waiting-dots { display: flex; gap: 5px; margin-top: 17px; }
  .waiting-dots i { width: 5px; height: 5px; border-radius: 50%; background: var(--amber); animation: dot-blink 1.5s ease-in-out infinite; }
  .waiting-dots i:nth-child(2) { animation-delay: 0.2s; }
  .waiting-dots i:nth-child(3) { animation-delay: 0.4s; }
  .guest-tip { display: flex; align-items: flex-start; gap: 10px; padding: 12px 13px; }
  .guest-tip-icon { flex: 0 0 auto; width: 32px; height: 32px; display: grid; place-items: center; border: 1px solid rgba(244, 223, 189, 0.13); border-radius: 50%; color: var(--amber); }
  .guest-tip p { color: var(--muted); font-size: 11.5px; line-height: 1.5; }
  .leave-link { align-self: center; margin-top: 1px; color: var(--faint); font-size: 11px; letter-spacing: 0.055em; }
  .leave-link:hover { color: var(--cream-soft) !important; }

  .leave-modal { width: min(470px, 100%); }
  .leave-copy { margin-top: -4px; color: var(--muted); font-size: 13.5px; line-height: 1.6; }
  .leave-actions { display: flex; justify-content: flex-end; gap: 9px; margin-top: 24px; }
  .mobile-start-dock { display: none; }

  @keyframes ring-breathe {
    0%, 100% { transform: scale(0.97); opacity: 0.28; }
    50% { transform: scale(1.025); opacity: 0.7; }
  }
  @keyframes dot-blink {
    0%, 100% { opacity: 0.3; transform: translateY(0); }
    50% { opacity: 1; transform: translateY(-3px); }
  }

  @media (max-width: 920px) {
    .lobby-grid { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 13px; }
    .seats-grid { grid-template-columns: 1fr; }
    .bot-grid { grid-template-columns: 1fr; }
    .bot-card { flex-direction: row; align-items: center; min-height: 60px; gap: 10px; padding: 9px 34px 9px 10px; }
    .bot-info { width: auto; flex: 1; }
    .bot-name { font-size: 14px; }
    .bot-desc { display: none; }
    .bot-add { top: 50%; right: 9px; transform: translateY(-50%); }
    .bot-card:hover:not(:disabled) .bot-add { transform: translateY(-50%); }
    .bot-avatar { width: 34px; height: 34px; }
    .seats-panel { padding: 16px 14px 14px; }
    .lobby-right { gap: 11px; }
  }

  @media (max-width: 700px) {
    .lobby-top { padding: calc(11px + var(--safe-top)) calc(15px + var(--safe-right)) 6px calc(15px + var(--safe-left)); }
    .lobby-top > .btn span { display: none; }
    .lobby-top > .btn { width: 40px; min-height: 40px; padding: 0 !important; border-radius: 50%; }
    .top-right { gap: 5px; }
    .room-code { padding: 5px 8px; font-size: 9.5px; }
    .lobby-main { padding: 3px calc(14px + var(--safe-right)) calc(92px + var(--safe-bottom)) calc(14px + var(--safe-left)); }
    .lobby-heading { margin: 3px 3px 14px; }
    .lobby-heading h1 { margin-top: 6px; font-size: clamp(30px, 9vw, 39px); }
    .lobby-heading p { margin-top: 6px; font-size: 12px; line-height: 1.5; }
    .lobby-grid { display: flex; flex-direction: column; gap: 12px; }
    .lobby-left, .lobby-right { width: 100%; gap: 11px; }
    .seats-panel { padding: 14px 13px 13px; }
    .panel-head { margin-bottom: 10px; }
    .panel-head h2, .network-head h2 { font-size: 21px; }
    .seats-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 6px; }
    .seat-card { min-height: 71px; padding: 8px 8px; gap: 7px; flex-direction: column; align-items: flex-start; justify-content: center; }
    .seat-avatar, .empty-seat-icon { width: 31px; height: 31px; font-size: 10px; }
    .empty-seat-icon :global(svg) { width: 15px; height: 15px; }
    .seat-copy { flex: 0 0 auto; gap: 2px; width: 100%; }
    .seat-name-row strong { font-size: 11.5px; }
    .you-tag { font-size: 7.5px; padding: 1px 4px; }
    .role-tag { font-size: 8px; gap: 3px; }
    .role-tag :global(svg) { width: 10px; height: 10px; }
    .seat-online { top: 9px; right: 9px; }
    .seat-card.empty strong { font-size: 10.5px; }
    .seat-card.empty .seat-copy span { font-size: 9px; }
    .seat-number { display: none; }
    .host-crown { width: 17px; height: 17px; right: -3px; bottom: -2px; }
    .host-crown :global(svg) { width: 10px; height: 10px; }
    .rules-strip { padding: 9px 11px; gap: 9px; }
    .rules-mode-icon { width: 34px; height: 34px; }
    .suit-icon { font-size: 20px; }
    .rule-chips { font-size: 9px; gap: 4px 9px; }
    .rule-chips :global(svg) { width: 12px; height: 12px; }
    .bot-panel, .network-panel { padding: 13px 12px 11px; }
    .start-panel { display: none; }
    .mobile-start-dock {
      position: absolute;
      left: 0;
      right: 0;
      bottom: 0;
      z-index: 40;
      display: flex;
      align-items: center;
      gap: 10px;
      padding: 10px calc(14px + var(--safe-right)) calc(10px + var(--safe-bottom)) calc(14px + var(--safe-left));
      border-top: 1px solid rgba(244, 223, 189, 0.12);
      background: linear-gradient(180deg, rgba(8, 12, 10, 0.8), rgba(8, 12, 10, 0.98));
      box-shadow: 0 -14px 36px rgba(0, 0, 0, 0.4);
      backdrop-filter: blur(14px);
      -webkit-backdrop-filter: blur(14px);
    }
    .dock-ready { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
    .dock-ready strong { color: var(--cream-soft); font-family: var(--font-label); font-size: 11px; font-weight: 600; letter-spacing: 0.075em; text-transform: uppercase; line-height: 1.15; white-space: nowrap; }
    .dock-ready small { color: var(--faint); font-size: 9.5px; line-height: 1.2; white-space: nowrap; }
    .mobile-start-dock .start-btn { flex: 0 0 auto; width: auto; min-height: 48px; height: 48px; padding: 0 16px; font-size: 12.5px; letter-spacing: 0.055em; gap: 7px; border-radius: 11px; }
    .mobile-start-dock .start-btn :global(svg) { width: 18px; height: 18px; }
    .bot-grid { grid-template-columns: 1fr; gap: 6px; }
    .bot-card { min-height: 54px; padding: 7px 35px 7px 8px; gap: 9px; }
    .bot-avatar { width: 32px; height: 32px; font-size: 13px; }
    .bot-name { font-size: 13.5px; }
    .bot-tag { font-size: 8px; }
    .adaptive-row { font-size: 10px; margin-bottom: 8px; }
    .network-panel { order: -2; }
    .bot-panel { order: -1; }
    .address-box code { font-size: 16px; padding: 0 6px; }
    .copy-btn { min-height: 40px; padding: 0 9px; font-size: 10.5px; }
    .network-head { margin-bottom: 8px; }
    .start-btn { min-height: 54px; }
    .ready-line { margin-bottom: 9px; }
    .leave-link { min-height: 38px; font-size: 10px; }
    .leave-actions { flex-direction: column-reverse; }
    .leave-actions .btn { width: 100%; }
    .leave-modal { width: 100%; }
  }

  @media (max-width: 365px) {
    .seats-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .seat-card { padding: 7px 6px; }
    .seat-avatar { width: 27px; height: 27px; }
    .room-code { display: none; }
  }

  @media (max-height: 760px) and (min-width: 701px) {
    .lobby-heading { margin-bottom: 12px; }
    .lobby-heading h1 { font-size: 37px; }
    .lobby-heading p { margin-top: 5px; font-size: 12px; }
    .lobby-left, .lobby-right { gap: 9px; }
    .network-panel { padding: 11px 13px 10px; }
    .network-head { margin-bottom: 7px; }
    .bot-panel { padding: 12px 13px 10px; }
    .bot-card { min-height: 112px; }
    .bot-desc { font-size: 9px; }
    .start-panel { padding: 10px 13px 9px; }
    .start-btn { min-height: 49px; }
    .seats-panel { padding: 14px 15px 13px; }
    .seat-card { min-height: 59px; }
    .rules-strip { padding: 8px 13px; }
  }
</style>
