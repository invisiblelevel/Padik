<script lang="ts">
  import Icon from './Icon.svelte';
  import { app, type RulesTab } from '../state.svelte';
  import { playSound } from '../sound';

  const ru = {
    kicker: 'Шпаргалка', title: 'Правила подъезда', close: 'Закрыть правила', tabsAria: 'Разделы правил', done: 'Понятно', version: 'Падик · версия 1.0.1A',
    tabs: { durak: 'Дурак', poker: 'Холдем', luck: 'Фарт', network: 'Сеть' },
    durak: {
      leadTitle: 'Дурак подкидной', lead: 'Цель — выйти из игры, сбросив все карты. Кто остался с картами последним, тот и дурак.',
      rules: [
        ['01', 'Раздача и козырь', 'Каждому по 6 карт. Нижняя карта колоды — козырная. Первым ходит игрок с младшим козырем; если козырей нет — с младшей карты.'],
        ['02', 'Живой бросок', 'Клик по карте в руке или перетаскивание на стол сразу отправляет её в атаку. Подходящие для подкидывания карты мягко подсвечиваются — докидывай их по одной.'],
        ['03', 'Отбой', 'Перетащи карту из руки на атаку или кликни по своей карте, затем по атаке. Если карта бьёт ровно одну открытую атаку, одиночный клик кроет её сразу.'],
        ['04', 'Перевод', 'Если переводной включён, перетащи карту того же достоинства на атаку до начала отбоя — или выбери её и кликни по атаке. Ход уйдёт следующему игроку.'],
        ['05', 'Только «Бито» и «Забрать»', 'Когда все карты покрыты, у атакующего появляется «Бито», у защищающегося — «Забрать». Других кнопок хода в игре нет: управляют карты. В одном коне — не больше шести атак (первый заход — до пяти), лимит считается по картам защитника в начале коня.'],
        ['06', 'Фарт-Джокер', 'С шансом фарта игрок получает в руку Джокера. Он бьёт любую карту, а обычной картой его не покрыть. Подкинуть Джокера можно только к Джокеру.'],
        ['07', 'Пагон', 'Уйти из игры с шестёркой на руках — значит повесить пагон. Позорный ярлык достаётся оставшемуся в дураках, боты обязательно прокомментируют, а ачивка «Пагонщик» ждёт самых упорных.'],
      ],
      callout: 'Колода 24, 36 или 52. Стол — подоконник, ступеньки, пол или случайный выбор перед каждой партией. Случайный стол не повторяется два раза подряд. За победы дают дворовые рубли и ачивки — смотри «Статистику» в меню.',
    },
    poker: {
      leadTitle: 'Техасский холдем', lead: 'Безлимитный холдем для 2–6 игроков. У каждого две закрытые карты, в центре — пять общих. Собирается лучшая комбинация из пяти карт.',
      howTitle: 'Как идёт раздача',
      steps: [
        'Дилер раздаёт по две карты. Малый и большой блайнды ставят вслепую: 10 и 20.',
        'До флопа — круг торгов. Затем на стол ложатся флоп (3 карты), тёрн (1) и ривер (1).',
        'На каждой улице можно сказать «Чек», «Колл», «Рейз» или «Фолд». Безлимит: можно поставить хоть весь стек.',
        'Если до вскрытия остался один — он забирает банк. Иначе вскрываются карты, и сильнейшая комбинация забирает банк.',
      ],
      callout: 'Блайнды растут каждые 8 раздач. Банк и сайд-поты делятся по вкладу игроков — по-честному.',
      ranksTitle: 'Старшинство рук',
      ranks: [
        ['Королевский флеш', 'A K Q J 10 одной масти'], ['Стрит-флеш', 'пять подряд одной масти'], ['Каре', 'четыре карты одного достоинства'],
        ['Фулл-хаус', 'тройка + пара'], ['Флеш', 'пять карт одной масти'], ['Стрит', 'пять подряд; туз может быть единицей'],
        ['Тройка (сет)', 'три карты одного достоинства'], ['Две пары', 'две разные пары'], ['Пара', 'две карты одного достоинства'], ['Старшая карта', 'если ничего не собралось'],
      ],
      terms: [['Чек', 'ставка не открыта, ходишь дальше'], ['Колл', 'уравнять ставку'], ['Рейз', 'поднять ставку'], ['Фолд', 'сбросить карты']],
    },
    luck: {
      eyebrow: 'Момент удачи', title: 'Фарт любит всех', lead: 'Небольшой шанс, который работает и на тебя, и на ботов. Судьба не смотрит, человек ты или программа.',
      durakTag: 'Дурак', durakTitle: 'Джокер в руке', durakText: 'В начале раздачи для каждого игрока отдельно бросается шанс фарта. Если повезло — он получает в руке Джокера. Джокер бьёт любую карту и делает руку сильнее.',
      pokerTag: 'Холдем', pokerTitle: 'Замена худшей карты', pokerText: 'После раздачи карманных карт фарт может заменить самую слабую карту. Замена происходит только если новая карта сильнее; готовая пара не ломается.',
      meter: 'Шанс фарта', low: '0% — без чудес', high: '15% — дикий фарт',
      facts: [
        'Шанс задаётся до игры: от 0 до 15%. По умолчанию — 7%.',
        'Бросок делается для каждого игрока каждый кон. Никаких покупок и скрытых бонусов.',
        'Когда фарт срабатывает, за столом появляется объявление, а в ленте — запись.',
        'Фарт — только шанс. Он не гарантирует победу и не отменяет умные ходы.',
      ],
    },
    network: {
      leadTitle: 'Стол по Wi-Fi', lead: 'Один игрок открывает стол, остальные подключаются по адресу. Интернет, аккаунты и сервера не нужны.',
      steps: [
        ['Хозяин:', '«По сети» → «Создать стол». Настрой игру и открой стол.'],
        ['Все — в одной сети:', 'один Wi-Fi или точка доступа с телефона. Мобильный интернет тут не поможет.'],
        ['Гости:', '«По сети» → «Подключиться» и вводят адрес вида 192.168.1.25:47321 с экрана хозяина.'],
        ['Хозяин добавляет ботов', 'или ждёт гостей и начинает раздачу. Все увидят стол одновременно.'],
      ],
      callout1: 'Если Windows спросит разрешение на доступ к сети при открытии стола — разреши. Адрес 127.0.0.1 означает, что Wi-Fi не найден: подключись к сети и открой стол заново.',
      callout2: 'В этой версии сеть работает по Wi-Fi или через точку доступа. Bluetooth-сопряжение не требуется — меньше настроек и стабильнее связь.',
      footnote: 'Если связь на секунду пропала, приложение само попробует вернуться за стол. Карты при этом остаются на месте.',
    },
  };
  const en = {
    kicker: 'Cheat sheet', title: 'Padik house rules', close: 'Close rules', tabsAria: 'Rule sections', done: 'Got it', version: 'Padik · version 1.0.1A',
    tabs: { durak: 'Durak', poker: 'Hold’em', luck: 'Luck', network: 'Network' },
    durak: {
      leadTitle: 'Podkidnoy Durak', lead: 'Get rid of every card first. Whoever is left holding cards last is the fool.',
      rules: [
        ['01', 'Deal and trump', 'Six cards each. The bottom card of the deck is the trump. The lowest trump leads first; if nobody has one, the lowest card leads.'],
        ['02', 'Live throw', 'Click a card in your hand or drag it onto the table to attack at once. Cards that fit the toss are softly highlighted — toss them one by one.'],
        ['03', 'Defending', 'Drag a card from your hand onto an attack, or click your card and then click the attack. If a card beats exactly one open attack, a single click covers it right away.'],
        ['04', 'Passing on', 'If passing is enabled, drag a card of the same rank onto an attack before any card is covered — or select it and click the attack. The turn moves to the next player.'],
        ['05', 'Only “Done” and “Take”', 'Once every attack is covered, the attacker sees “Done” and the defender sees “Take”. There are no other move buttons: the cards do the work. A bout has at most six attacks (the opening up to five), counted from the defender’s hand at the start of the bout.'],
        ['06', 'Lucky Joker', 'With a roll of luck a player gets a Joker in hand. It beats any card and no ordinary card beats it. A Joker can only be tossed onto another Joker.'],
        ['07', 'Pagon', 'Leaving the game with a six as your very last card means hanging a pagon. The shameful badge goes to whoever is left as the fool; bots will definitely comment, and the “Pagon Slinger” achievement awaits the persistent.'],
      ],
      callout: 'Decks come in 24, 36 or 52 cards. Tables — windowsill, stairs, floor or a random pick before every game. The random table never repeats twice in a row. Wins pay yard rubles and unlock achievements — see Statistics in the main menu.',
    },
    poker: {
      leadTitle: 'Texas Hold’em', lead: 'No-limit Hold’em for 2–6 players. Everyone gets two private cards and shares five on the board. Make the best five-card hand.',
      howTitle: 'How a hand runs',
      steps: [
        'The dealer gives everyone two cards. Small and big blinds post 10 and 20 blind.',
        'Betting starts before the flop. Then come the flop (3 cards), turn (1) and river (1).',
        'On each street you can check, call, raise or fold. No-limit means you can put in your whole stack.',
        'If only one player remains before showdown, they take the pot. Otherwise the best hand wins at showdown.',
      ],
      callout: 'Blinds rise every 8 hands. The pot and side pots are split by each player’s contribution — fair and square.',
      ranksTitle: 'Hand rankings',
      ranks: [
        ['Royal flush', 'A K Q J 10 of one suit'], ['Straight flush', 'five in a row, one suit'], ['Four of a kind', 'four cards of one rank'],
        ['Full house', 'three of a kind + a pair'], ['Flush', 'five cards of one suit'], ['Straight', 'five in a row; ace can play low'],
        ['Three of a kind', 'three cards of one rank'], ['Two pair', 'two different pairs'], ['One pair', 'two cards of one rank'], ['High card', 'when nothing else is made'],
      ],
      terms: [['Check', 'no bet to call, pass the action'], ['Call', 'match the current bet'], ['Raise', 'increase the bet'], ['Fold', 'give up your cards']],
    },
    luck: {
      eyebrow: 'A touch of luck', title: 'Luck loves everyone', lead: 'A small chance that works for you and for bots alike. Fate does not care whether you are a person or a program.',
      durakTag: 'Durak', durakTitle: 'Joker in hand', durakText: 'At the start of a deal each player rolls their own luck chance. On a hit they get a Joker in hand. It beats any card and makes the hand stronger.',
      pokerTag: 'Hold’em', pokerTitle: 'Replace the weakest card', pokerText: 'After hole cards are dealt, luck may replace your weakest card. It only happens when the new card is stronger; a made pair is never broken.',
      meter: 'Luck chance', low: '0% — no miracles', high: '15% — wild luck',
      facts: [
        'Set before the game: from 0 to 15%. Default — 7%.',
        'A fresh roll is made for every player every hand. No purchases and no hidden bonuses.',
        'When luck strikes, the table shows an announcement and the feed records it.',
        'Luck is only a chance. It does not guarantee a win and does not replace smart play.',
      ],
    },
    network: {
      leadTitle: 'A table over Wi‑Fi', lead: 'One player opens the table, the rest join by address. No internet, accounts or servers required.',
      steps: [
        ['The host:', '“Play by network” → “Host a table”. Set the game up and open the table.'],
        ['Everyone on one network:', 'the same Wi‑Fi or a phone hotspot. Mobile data alone will not work.'],
        ['Guests:', '“Play by network” → “Join a table” and enter the address from the host, e.g. 192.168.1.25:47321.'],
        ['The host adds bots', 'or waits for guests and deals. Everyone sees the table at the same time.'],
      ],
      callout1: 'If Windows asks for network access when you open the table — allow it. An address of 127.0.0.1 means no Wi‑Fi was found: connect to a network and open the table again.',
      callout2: 'This version plays over Wi‑Fi or a hotspot. No Bluetooth pairing is needed — fewer settings and a steadier connection.',
      footnote: 'If the connection drops for a moment, the app tries to return to the table on its own. Your cards stay in place.',
    },
  };
  const S = $derived(app.language === 'ru' ? ru : en);
  const tabs = $derived<{ id: RulesTab; label: string; icon: string }[]>([
    { id: 'durak', label: S.tabs.durak, icon: 'cards' },
    { id: 'poker', label: S.tabs.poker, icon: 'chip' },
    { id: 'luck', label: S.tabs.luck, icon: 'sparkles' },
    { id: 'network', label: S.tabs.network, icon: 'wifi' },
  ]);
  function selectTab(tab: RulesTab) { app.rulesTab = tab; playSound('click'); }
  function close() { app.closeRules(); playSound('click'); }
</script>

<svelte:window onkeydown={(event) => { if (event.key === 'Escape' && app.rulesOpen) close(); }} />

{#if app.rulesOpen}
  <div class="overlay rules-overlay" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) close(); }}>
    <div class="modal-card rules-card" role="dialog" aria-modal="true" aria-labelledby="rules-title">
      <div class="modal-head rules-head">
        <div><div class="eyebrow">{S.kicker}</div><h2 class="modal-title" id="rules-title">{S.title}</h2></div>
        <button class="modal-close" type="button" onclick={close} aria-label={S.close}><Icon name="close" size={19} /></button>
      </div>
      <div class="rules-tabs" role="tablist" aria-label={S.tabsAria}>
        {#each tabs as tab}
          <button class="rules-tab" class:active={app.rulesTab === tab.id} type="button" role="tab" aria-selected={app.rulesTab === tab.id} onclick={() => selectTab(tab.id)}>
            <Icon name={tab.icon} size={16} /> {tab.label}
          </button>
        {/each}
      </div>
      <div class="rules-body">
        {#if app.rulesTab === 'durak'}
          <div class="rules-lead"><span class="lead-suit red">♥</span><div><h3>{S.durak.leadTitle}</h3><p>{S.durak.lead}</p></div></div>
          <div class="rule-grid">
            {#each S.durak.rules as rule}
              <section><h4><b>{rule[0]}</b> {rule[1]}</h4><p>{rule[2]}</p></section>
            {/each}
          </div>
          <div class="rules-callout"><Icon name="info" size={17} /><span>{S.durak.callout}</span></div>
        {:else if app.rulesTab === 'poker'}
          <div class="rules-lead"><span class="lead-suit dark">♠</span><div><h3>{S.poker.leadTitle}</h3><p>{S.poker.lead}</p></div></div>
          <div class="poker-rules-grid">
            <section>
              <h3>{S.poker.howTitle}</h3>
              <ol class="step-list">
                {#each S.poker.steps as step, index}<li><b>{index + 1}</b><span>{step}</span></li>{/each}
              </ol>
              <div class="rules-callout small"><Icon name="info" size={15} /><span>{S.poker.callout}</span></div>
            </section>
            <section>
              <h3>{S.poker.ranksTitle}</h3>
              <ol class="rank-list">
                {#each S.poker.ranks as rank, index}<li><b>{String(index + 1).padStart(2, '0')}</b><span><strong>{rank[0]}</strong><small>{rank[1]}</small></span></li>{/each}
              </ol>
            </section>
          </div>
          <div class="poker-terms">{#each S.poker.terms as term}<span><b>{term[0]}</b> — {term[1]}</span>{/each}</div>
        {:else if app.rulesTab === 'luck'}
          <div class="luck-hero"><div class="luck-seal"><Icon name="sparkles" size={31} /></div><div><div class="eyebrow no-line">{S.luck.eyebrow}</div><h3>{S.luck.title}</h3><p>{S.luck.lead}</p></div></div>
          <div class="luck-grid">
            <section class="luck-rule-card"><span class="luck-card-tag"><Icon name="cards" size={15} /> {S.luck.durakTag}</span><h4>{S.luck.durakTitle}</h4><p>{S.luck.durakText}</p></section>
            <section class="luck-rule-card"><span class="luck-card-tag"><Icon name="chip" size={15} /> {S.luck.pokerTag}</span><h4>{S.luck.pokerTitle}</h4><p>{S.luck.pokerText}</p></section>
          </div>
          <div class="luck-meter-demo"><div class="demo-head"><span>{S.luck.meter}</span><strong>7%</strong></div><div class="demo-track"><i></i></div><div class="demo-labels"><span>{S.luck.low}</span><span>{S.luck.high}</span></div></div>
          <ul class="luck-facts">{#each S.luck.facts as fact}<li><Icon name="check" size={16} /><span>{fact}</span></li>{/each}</ul>
        {:else}
          <div class="rules-lead"><span class="lead-suit amber">✦</span><div><h3>{S.network.leadTitle}</h3><p>{S.network.lead}</p></div></div>
          <ol class="network-steps">{#each S.network.steps as step, index}<li><b>{index + 1}</b><div><strong>{step[0]}</strong> {step[1]}</div></li>{/each}</ol>
          <div class="rules-callout"><Icon name="info" size={17} /><span>{S.network.callout1}</span></div>
          <div class="rules-callout"><Icon name="wifi" size={17} /><span>{S.network.callout2}</span></div>
          <p class="network-footnote">{S.network.footnote}</p>
        {/if}
      </div>
      <div class="rules-footer"><span><Icon name="cards" size={15} /> {S.version}</span><button class="btn btn-primary btn-sm" type="button" onclick={close}>{S.done}</button></div>
    </div>
  </div>
{/if}

<style>
  .rules-overlay { z-index: 120; }
  .rules-card {
    width: min(850px, 100%);
    max-height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    padding: 26px 28px 0;
  }
  .rules-head { flex: 0 0 auto; margin-bottom: 16px; }
  .rules-tabs {
    flex: 0 0 auto;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 5px;
    padding: 4px;
    margin-bottom: 18px;
    border: 1px solid rgba(244, 223, 189, 0.09);
    border-radius: 11px;
    background: rgba(4, 8, 6, 0.42);
  }
  .rules-tab {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    min-height: 40px;
    padding: 0 6px;
    border: 1px solid transparent;
    border-radius: 8px;
    background: transparent;
    color: #a09a8d;
    font-family: var(--font-label);
    font-size: 13px;
    font-weight: 500;
    letter-spacing: 0.05em;
    transition: background 0.18s ease, color 0.18s ease, border-color 0.18s ease;
  }
  .rules-tab:hover { color: var(--cream); background: rgba(255, 255, 255, 0.045); }
  .rules-tab.active {
    color: #1b140b;
    background: linear-gradient(180deg, #f0b563, #dc9942);
    border-color: rgba(255, 221, 163, 0.8);
    font-weight: 700;
    box-shadow: 0 5px 14px rgba(208, 129, 43, 0.22), inset 0 1px 0 rgba(255, 255, 255, 0.32);
  }
  .rules-body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 1px 6px 16px 1px;
    color: #c5bca9;
    font-size: 13px;
    line-height: 1.6;
  }
  .rules-body h3 { font-family: var(--font-display); font-size: 23px; font-weight: 400; line-height: 1.15; color: #f5e8d4; }
  .rules-body h4 { display: flex; align-items: center; gap: 8px; margin-bottom: 5px; color: #f1e3cc; font-family: var(--font-label); font-size: 13.5px; font-weight: 600; letter-spacing: 0.035em; }
  .rules-body h4 b { display: inline-grid; place-items: center; min-width: 23px; height: 19px; padding: 0 4px; border: 1px solid rgba(231, 165, 77, 0.26); border-radius: 5px; color: var(--amber); font-family: var(--font-label); font-size: 9px; font-weight: 600; letter-spacing: 0.04em; }
  .rules-body p { color: #b7ae9c; }
  .rules-lead { display: flex; align-items: flex-start; gap: 15px; margin-bottom: 18px; }
  .rules-lead .lead-suit { flex: 0 0 auto; display: grid; place-items: center; width: 58px; height: 66px; border-radius: 9px; border: 1px solid #d8c7a6; background: linear-gradient(145deg, #fff8e9, #dfceb0); font-family: Georgia, 'Times New Roman', serif; font-size: 39px; line-height: 1; box-shadow: 0 7px 16px rgba(0, 0, 0, 0.35), inset 0 1px 0 rgba(255, 255, 255, 0.7); transform: rotate(-4deg); }
  .lead-suit.red { color: #ae322c; }
  .lead-suit.dark { color: #161b18; transform: rotate(4deg); }
  .lead-suit.amber { color: #ad6e24; font-size: 33px; transform: rotate(-3deg); }
  .rules-lead h3 { margin-bottom: 5px; font-size: 27px; }
  .rules-lead p { max-width: 610px; margin: 0; color: #c2b8a5; font-size: 13.5px; line-height: 1.58; }
  .rule-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 11px 19px; }
  .rule-grid section { padding: 12px 13px 11px; border: 1px solid rgba(244, 223, 189, 0.085); border-radius: 10px; background: rgba(5, 9, 7, 0.25); }
  .rule-grid p { margin: 0; font-size: 12px; line-height: 1.56; }
  .rules-callout { display: flex; align-items: flex-start; gap: 8px; margin-top: 15px; padding: 10px 12px; border: 1px solid rgba(231, 165, 77, 0.18); border-radius: 10px; background: rgba(76, 52, 23, 0.24); color: #dbc096; font-size: 11.5px; line-height: 1.55; }
  .rules-callout :global(svg) { flex: 0 0 auto; margin-top: 1px; color: var(--amber); opacity: 0.85; }
  .rules-callout.small { margin-top: 11px; font-size: 10.5px; }
  .rules-callout code, .network-steps code { padding: 1px 5px; border-radius: 4px; background: rgba(0, 0, 0, 0.25); color: #ffe0aa; font-family: 'Manrope Variable', Consolas, monospace; font-size: 0.95em; }
  .rules-body code { padding: 1px 5px; border-radius: 4px; background: rgba(0, 0, 0, 0.25); color: #ffe0aa; font-family: 'Manrope Variable', Consolas, monospace; font-size: 0.95em; }

  .poker-rules-grid { display: grid; grid-template-columns: 1.05fr 0.95fr; gap: 22px; align-items: start; }
  .poker-rules-grid h3 { margin-bottom: 10px; font-size: 19px; }
  .step-list { list-style: none; display: flex; flex-direction: column; gap: 10px; margin: 0; padding: 0; }
  .step-list li { display: flex; align-items: flex-start; gap: 9px; font-size: 12px; line-height: 1.55; color: #bbb19f; }
  .step-list b { flex: 0 0 auto; display: grid; place-items: center; width: 22px; height: 22px; margin-top: 0; border-radius: 50%; border: 1px solid rgba(231, 165, 77, 0.3); background: rgba(231, 165, 77, 0.08); color: var(--amber-light); font-family: var(--font-label); font-size: 10px; font-weight: 600; }
  .rank-list { list-style: none; display: flex; flex-direction: column; gap: 0; margin: 0; padding: 0; border-top: 1px solid rgba(244, 223, 189, 0.08); }
  .rank-list li { display: flex; align-items: center; gap: 8px; padding: 5px 1px; border-bottom: 1px solid rgba(244, 223, 189, 0.07); }
  .rank-list li > b { color: #9b7a4f; font-family: var(--font-label); font-size: 9px; font-weight: 600; letter-spacing: 0.05em; }
  .rank-list span { display: flex; flex-direction: column; gap: 0; }
  .rank-list strong { color: #eadbc4; font-size: 11.5px; font-weight: 650; line-height: 1.3; }
  .rank-list small { color: #948c7d; font-size: 10px; line-height: 1.3; }
  .poker-terms { display: flex; flex-wrap: wrap; gap: 6px 8px; margin-top: 16px; }
  .poker-terms span { padding: 5px 9px; border: 1px solid rgba(244, 223, 189, 0.1); border-radius: 7px; background: rgba(5, 9, 7, 0.25); color: #a9a08f; font-size: 10.5px; }
  .poker-terms b { color: #e6c38c; font-weight: 650; }

  .luck-hero { display: flex; align-items: center; gap: 15px; margin-bottom: 17px; }
  .luck-seal { flex: 0 0 auto; width: 62px; height: 62px; display: grid; place-items: center; border: 1px solid rgba(255, 204, 128, 0.46); border-radius: 50%; background: radial-gradient(circle at 36% 28%, #946b3c, #3c2a16 72%); color: #ffdc9e; box-shadow: 0 7px 22px rgba(0, 0, 0, 0.36), 0 0 22px rgba(231, 165, 77, 0.16); }
  .luck-hero h3 { margin-top: 2px; font-size: 26px; }
  .luck-hero p { margin: 4px 0 0; font-size: 12.5px; line-height: 1.55; }
  .luck-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 11px; }
  .luck-rule-card { padding: 14px 14px 12px; border: 1px solid rgba(231, 165, 77, 0.16); border-radius: 11px; background: linear-gradient(135deg, rgba(76, 53, 26, 0.28), rgba(5, 9, 7, 0.21)); }
  .luck-card-tag { display: inline-flex; align-items: center; gap: 5px; color: #ddb57e; font-family: var(--font-label); font-size: 10px; font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; }
  .luck-rule-card h4 { margin: 7px 0 5px; font-family: var(--font-display); font-size: 20px; font-weight: 400; letter-spacing: 0; color: #f5e6cf; }
  .luck-rule-card p { margin: 0; font-size: 12px; line-height: 1.58; }
  .luck-meter-demo { margin-top: 15px; padding: 11px 13px 9px; border: 1px solid rgba(244, 223, 189, 0.085); border-radius: 10px; background: rgba(5, 9, 7, 0.25); }
  .demo-head { display: flex; justify-content: space-between; align-items: baseline; color: var(--amber-light); font-family: var(--font-label); font-size: 11px; font-weight: 600; letter-spacing: 0.1em; text-transform: uppercase; }
  .demo-head strong { font-family: var(--font-display); font-size: 22px; font-weight: 400; letter-spacing: 0; }
  .demo-track { height: 5px; margin-top: 7px; overflow: hidden; border-radius: 99px; background: rgba(244, 223, 189, 0.14); }
  .demo-track i { display: block; width: 46.6%; height: 100%; border-radius: inherit; background: linear-gradient(90deg, #c58c43, #ffd28d); box-shadow: 0 0 12px rgba(231, 165, 77, 0.4); }
  .demo-labels { display: flex; justify-content: space-between; margin-top: 5px; color: #7c7568; font-size: 9.5px; }
  .luck-facts { list-style: none; display: flex; flex-direction: column; gap: 7px; margin: 14px 0 0; padding: 0; }
  .luck-facts li { display: flex; align-items: flex-start; gap: 7px; color: #b8ae9d; font-size: 12px; line-height: 1.48; }
  .luck-facts :global(svg) { flex: 0 0 auto; margin-top: 1px; color: var(--amber); opacity: 0.85; }

  .network-steps { list-style: none; display: flex; flex-direction: column; gap: 11px; margin: 0; padding: 0; }
  .network-steps li { display: flex; align-items: flex-start; gap: 11px; padding: 10px 12px; border: 1px solid rgba(244, 223, 189, 0.085); border-radius: 10px; background: rgba(5, 9, 7, 0.25); color: #b9af9d; font-size: 12.5px; line-height: 1.55; }
  .network-steps b { flex: 0 0 auto; display: grid; place-items: center; width: 25px; height: 25px; border-radius: 50%; border: 1px solid rgba(231, 165, 77, 0.3); background: rgba(231, 165, 77, 0.08); color: var(--amber-light); font-family: var(--font-label); font-size: 11px; font-weight: 600; }
  .network-steps strong { color: #f0dfc6; font-weight: 650; }
  .network-footnote { margin: 13px 0 0; color: #817a6d; font-size: 11px; line-height: 1.5; }

  .rules-footer { flex: 0 0 auto; display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 12px 0 14px; border-top: 1px solid rgba(244, 223, 189, 0.09); }
  .rules-footer > span { display: inline-flex; align-items: center; gap: 6px; color: #7f786b; font-family: var(--font-label); font-size: 9.5px; font-weight: 500; letter-spacing: 0.1em; text-transform: uppercase; }
  .rules-footer .btn { min-height: 39px; padding: 0 20px; }

  @media (max-width: 640px) {
    .rules-overlay { padding: 8px; align-items: flex-end; }
    .rules-card { width: 100%; max-height: 100%; padding: 19px 15px 0; border-radius: 20px; }
    .rules-head { margin-bottom: 11px; }
    .rules-head .modal-title { font-size: 26px; }
    .rules-tabs { gap: 3px; padding: 3px; margin-bottom: 13px; border-radius: 10px; }
    .rules-tab { min-height: 38px; font-size: 11px; gap: 4px; padding: 0 2px; letter-spacing: 0.025em; }
    .rules-tab :global(svg) { width: 14px; height: 14px; }
    .rules-body { padding-right: 0; padding-bottom: 12px; font-size: 12px; }
    .rules-lead { gap: 11px; margin-bottom: 13px; }
    .rules-lead .lead-suit { width: 44px; height: 53px; font-size: 31px; border-radius: 7px; }
    .rules-lead h3 { font-size: 23px; margin-bottom: 3px; }
    .rules-lead p { font-size: 12px; line-height: 1.5; }
    .rule-grid { grid-template-columns: 1fr; gap: 8px; }
    .rule-grid section { padding: 10px 11px; }
    .rule-grid p { font-size: 11.5px; line-height: 1.52; }
    .rules-body h4 { font-size: 12.5px; }
    .poker-rules-grid { grid-template-columns: 1fr; gap: 17px; }
    .luck-hero { gap: 11px; margin-bottom: 13px; }
    .luck-seal { width: 49px; height: 49px; }
    .luck-seal :global(svg) { width: 25px; height: 25px; }
    .luck-hero h3 { font-size: 23px; }
    .luck-grid { grid-template-columns: 1fr; gap: 8px; }
    .luck-rule-card { padding: 11px 12px 10px; }
    .luck-rule-card h4 { font-size: 19px; }
    .luck-rule-card p { font-size: 11.5px; }
    .luck-facts li { font-size: 11.5px; }
    .network-steps { gap: 8px; }
    .network-steps li { padding: 9px 10px; font-size: 11.5px; }
    .rules-callout { padding: 9px 10px; font-size: 11px; }
    .rules-footer { padding: 10px 0 calc(10px + var(--safe-bottom)); }
    .rules-footer > span { font-size: 8.5px; }
    .rank-list li { padding: 4px 1px; }
  }
</style>
