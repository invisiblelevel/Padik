export type Lang = 'ru' | 'en';
export type LocaleMode = 'auto' | 'en' | 'ru';

export function detectLanguage(mode: LocaleMode, systemLanguage: string | undefined): Lang {
  if (mode === 'ru' || mode === 'en') return mode;
  return /^ru(?:-|_|$)/i.test(systemLanguage ?? '') ? 'ru' : 'en';
}

const ERROR_EN: Record<string, string> = {
  'Нельзя войти после старта партии': 'You cannot join after the game has started',
  'За столом нет свободных мест': 'The table is full',
  'Игрок уже в комнате': 'The player is already in the room',
  'Нужно минимум 2 игрока': 'At least 2 players are required',
  'Выбери хотя бы одну карту': 'Choose at least one card',
  'Ты уже вышел из игры': 'You have already left the game',
  'Защищающийся не может атаковать': 'The defender cannot attack',
  'Сейчас ходит другой игрок': 'It is another player’s turn',
  'Одна и та же карта выбрана дважды': 'The same card was selected twice',
  'На стол больше не поместится столько карт': 'No more cards can be added to the table',
  'За один заход можно класть карты только одного достоинства': 'Only cards of one rank can be played in a single move',
  'Подкидывать можно только карты достоинства, уже лежащего на столе': 'You can only toss cards of a rank already on the table',
  'Сейчас отбивается другой игрок': 'Another player is defending right now',
  'Сейчас не время отбиваться': 'It is not time to defend',
  'Козырь не задан': 'The trump suit is not set',
  'Нет такой пары на столе': 'There is no such pair on the table',
  'Эта карта уже отбита': 'That card is already covered',
  'Карты нет в руке': 'That card is not in your hand',
  'Эта карта не бьёт атаку': 'That card does not beat the attack',
  'Переводной режим выключен': 'Passing is disabled in this game',
  'Переводить может только защищающийся': 'Only the defender can pass the attack on',
  'Сейчас переводить нельзя': 'You cannot pass the attack on right now',
  'Перевести можно только до начала отбоя': 'You can only pass the attack on before any card is covered',
  'Перевести можно только картой того же достоинства': 'You can only pass with a card of the same rank',
  'Переводить не на кого': 'There is nobody to pass the attack to',
  'У следующего игрока не хватит карт, чтобы отбиться': 'The next player does not have enough cards to defend',
  'Защищающийся не пасует — он бьётся или забирает': 'The defender cannot pass — defend or take',
  'Сейчас решает другой игрок': 'Another player is deciding right now',
  'Стол пуст': 'The table is empty',
  'Нельзя сказать «бито», пока не все карты отбиты': 'You cannot say “done” until every attack is covered',
  'Взять карты может только защищающийся': 'Only the defender can take cards',
  'Сейчас не время забирать': 'It is not time to take cards',
  'На столе нет карт': 'There are no cards on the table',
  'Партия сейчас не идёт': 'The game is not in progress',
  'Игрок не найден': 'Player not found',
  'Следующая раздача сейчас недоступна': 'The next hand is not available yet',
  'Раздача сейчас не идёт': 'No hand is in progress',
  'Раздача уже закончена': 'The hand is already over',
  'Ставка не уравнена — нужно коллировать или пасовать': 'The bet is not matched — call or fold',
  'Ставки уже равны — сыграй чек': 'The bets are already equal — check',
  'Укажи сумму, до которой поднимаешь ставку': 'Enter the total amount of your raise',
  'У тебя не осталось фишек': 'You have no chips left',
  'Рейз должен быть больше текущей ставки': 'A raise must be greater than the current bet',
  'Недостаточно фишек для такого рейза': 'Not enough chips for that raise',
  'Неизвестное действие (доступны fold, check, call, raise)': 'Unknown action (fold, check, call and raise are available)',
  'Бот не может сейчас ходить': 'The bot cannot act right now',
  'В Дураке следующая раздача начинается реваншем': 'In Durak the next deal starts with a rematch',
  'Это действие не относится к Дураку': 'That action does not belong to Durak',
  'Это действие не относится к покеру': 'That action does not belong to poker',
  'Ботов можно добавлять только до раздачи': 'Bots can only be added before the game starts',
  'Игрок не найден в комнате': 'Player not found in the room',
  'Партия уже идёт': 'The game is already in progress',
  'Реванш доступен после окончания партии': 'A rematch is available once the game is over',
  'Это может сделать только хозяин стола': 'Only the host can do that',
  'Не удалось собрать пакет': 'Could not build the packet',
  'Партия уже идёт. Попроси хозяина стола начать реванш или подожди новую.': 'The game is already in progress. Ask the host for a rematch or wait for a new one.',
  'Соединение устарело — переподключись к столу.': 'The connection is outdated — reconnect to the table.',
  'Стол временно недоступен': 'The table is temporarily unavailable',
  'Не удалось определить порт стола': 'Could not determine the table port',
  'Сессия недоступна': 'The session is unavailable',
  'Сетевое состояние недоступно': 'The network state is unavailable',
  'Сетевой стол не открыт': 'No LAN table is open',
  'Стол ещё не собран': 'The table has not been set up yet',
  'Хозяин закрыл стол.': 'The host closed the table.',
  'Хозяин закрыл стол': 'The host closed the table',
  'Адрес непонятный. Пример: 192.168.1.25:47321': 'That address does not look right. Example: 192.168.1.25:47321',
  'Партия уже идёт. Подключиться можно, когда хозяин начнёт новую.': 'The game is already in progress. You can join when the host starts a new one.',
  'Не получилось достучаться до стола. Проверь адрес и Wi-Fi.': 'Could not reach the table. Check the address and Wi-Fi.',
  'Не удалось открыть сетевое соединение.': 'Could not open the network connection.',
  'Связь со столом потеряна. Если хозяин ещё в сети — зайди заново по адресу.': 'Connection to the table was lost. If the host is still online, join again by address.',
  'Связь восстанавливается. Секунду…': 'Reconnecting. One moment…',
  'Нет связи со столом. Пробуем переподключиться…': 'No connection to the table. Trying to reconnect…',
  'Нет связи — ждём переподключения': 'No connection — waiting to reconnect',
  'Не получилось скопировать. Перепиши адрес вручную.': 'Could not copy. Type the address manually.',
  'Что-то пошло не так': 'Something went wrong',
  'Стол будет распущен. Позывной и настройки звука останутся с тобой.': 'The table will be dissolved. Your nickname and sound settings will be kept.',
  'Связь со столом потеряна. Если хозяин всё ещё в сети — зайди заново по адресу.': 'Connection to the table was lost. If the host is still online, join again by address.',
};

const ERROR_PATTERNS: [RegExp, (...groups: string[]) => string][] = [
  [/^Карты (.+) нет в руке$/, (id) => `Card ${id} is not in your hand`],
  [/^Минимальный рейз — до (\d+)$/, (n) => `Minimum raise is to ${n}`],
  [/^Не удалось занять порт для стола \(пробовали (\d+)–(\d+)\): (.+)$/, (a, b, e) => `Could not reserve a port for the table (tried ${a}–${b}): ${e}`],
  [/^Не удалось определить порт стола: (.+)$/, (e) => `Could not determine the table port: ${e}`],
];

/** Backend and network errors are authored in Russian; map them for the EN UI. */
export function localizeError(message: string, lang: Lang): string {
  if (lang === 'ru' || !message) return message;
  const clean = message.trim();
  if (ERROR_EN[clean]) return ERROR_EN[clean];
  for (const [pattern, build] of ERROR_PATTERNS) {
    const match = clean.match(pattern);
    if (match) return build(...match.slice(1));
  }
  return clean;
}
