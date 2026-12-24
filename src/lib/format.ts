import type { Card, DurakRules, GameSnapshot, Suit } from './types';

export const SUITS: Suit[] = ['spades', 'hearts', 'clubs', 'diamonds'];

export function suitSymbol(suit: Suit): string {
  return { clubs: '♣', diamonds: '♦', hearts: '♥', spades: '♠' }[suit];
}

export function suitName(suit: Suit | null, lang: 'ru' | 'en' = 'ru'): string {
  if (!suit) return '';
  if (lang === 'en') return { clubs: 'clubs', diamonds: 'diamonds', hearts: 'hearts', spades: 'spades' }[suit];
  return { clubs: 'трефы', diamonds: 'бубны', hearts: 'червы', spades: 'пики' }[suit];
}

export function isRedSuit(suit: Suit): boolean {
  return suit === 'hearts' || suit === 'diamonds';
}

export function isRedCard(card: Card): boolean {
  return !card.joker && isRedSuit(card.suit);
}

export function rankLabel(rank: number): string {
  return ({ 11: 'J', 12: 'Q', 13: 'K', 14: 'A', 15: '★' } as Record<number, string>)[rank] ?? String(rank);
}

export function cardLabel(card: Card): string {
  return card.joker ? 'Джокер' : `${rankLabel(card.rank)}${suitSymbol(card.suit)}`;
}

export function cardAria(card: Card, lang: 'ru' | 'en' = 'ru'): string {
  if (card.joker) return lang === 'en' ? 'Joker — beats any card' : 'Джокер — бьёт любую карту';
  if (lang === 'en') {
    const ranks: Record<number, string> = {
      2: 'two', 3: 'three', 4: 'four', 5: 'five', 6: 'six', 7: 'seven', 8: 'eight', 9: 'nine',
      10: 'ten', 11: 'jack', 12: 'queen', 13: 'king', 14: 'ace',
    };
    return `${ranks[card.rank] ?? card.rank} of ${suitName(card.suit, 'en')}`;
  }
  const ranks: Record<number, string> = {
    2: 'двойка', 3: 'тройка', 4: 'четвёрка', 5: 'пятёрка', 6: 'шестёрка', 7: 'семёрка',
    8: 'восьмёрка', 9: 'девятка', 10: 'десятка', 11: 'валет', 12: 'дама', 13: 'король', 14: 'туз',
  };
  return `${ranks[card.rank] ?? card.rank}, ${suitName(card.suit, lang)}`;
}

export function sortDurakHand(hand: Card[], trump: Suit | null): Card[] {
  const normalSuits: Suit[] = ['spades', 'hearts', 'clubs', 'diamonds'];
  const suitIndex = (suit: Suit) => normalSuits.indexOf(suit);
  return [...hand].sort((a, b) => {
    const aTrump = !a.joker && a.suit === trump ? 1 : 0;
    const bTrump = !b.joker && b.suit === trump ? 1 : 0;
    if (aTrump !== bTrump) return aTrump - bTrump;
    if (a.joker !== b.joker) return a.joker ? 1 : -1;
    if (aTrump && bTrump) return a.rank - b.rank;
    if (a.suit !== b.suit) return suitIndex(a.suit) - suitIndex(b.suit);
    return a.rank - b.rank;
  });
}

export function sortPokerHand(hand: Card[]): Card[] {
  return [...hand].sort((a, b) => b.rank - a.rank || a.suit.localeCompare(b.suit));
}

export function beats(attack: Card, defender: Card, trump: Suit | null): boolean {
  if (defender.joker) return true;
  if (attack.joker) return false;
  if (!trump) return false;
  if (defender.suit === attack.suit) return defender.rank > attack.rank;
  return defender.suit === trump && attack.suit !== trump;
}

export function tableAllBeaten(snapshot: GameSnapshot): boolean {
  return snapshot.tablePairs.length > 0 && snapshot.tablePairs.every((p) => p.defense !== null);
}

export function cardKey(card: Card): string {
  return card.joker ? 'J' : `${card.suit}-${card.rank}`;
}

export function plural(n: number, forms: [string, string, string]): string {
  const n10 = Math.abs(n) % 10;
  const n100 = Math.abs(n) % 100;
  if (n10 === 1 && n100 !== 11) return forms[0];
  if (n10 >= 2 && n10 <= 4 && (n100 < 12 || n100 > 14)) return forms[1];
  return forms[2];
}

export function cardCountLabel(n: number): string {
  return `${n} ${plural(n, ['карта', 'карты', 'карт'])}`;
}

export function chipsLabel(n: number): string {
  return new Intl.NumberFormat('ru-RU').format(n);
}

export function initials(name: string): string {
  return name
    .trim()
    .split(/\s+/)
    .slice(0, 2)
    .map((part) => part[0] ?? '')
    .join('')
    .toUpperCase() || '?';
}

const BOT_NAME_ALIASES: [string, string][] = [
  ['Васян', 'Vasyan'],
  ['Серёга', 'Seryoga'],
  ['Мастер', 'Master'],
];

export function displayPlayerName(name: string, lang: 'ru' | 'en'): string {
  if (lang === 'ru') return name;
  for (const [ru, en] of BOT_NAME_ALIASES) {
    if (name.startsWith(ru)) return name.replace(ru, en);
  }
  return name;
}

export function avatarTone(id: string): number {
  let hash = 0;
  for (let i = 0; i < id.length; i++) hash = (hash * 31 + id.charCodeAt(i)) >>> 0;
  return hash % 5;
}

const AVATAR_GRADIENTS = [
  'linear-gradient(145deg, #806941, #483820)',
  'linear-gradient(145deg, #436e59, #1e3a2d)',
  'linear-gradient(145deg, #7b4d3a, #422b22)',
  'linear-gradient(145deg, #52627a, #283444)',
  'linear-gradient(145deg, #685574, #372c40)',
];

export function avatarGradient(id: string): string {
  return AVATAR_GRADIENTS[avatarTone(id) % AVATAR_GRADIENTS.length];
}

export function streetLabel(street: string): string {
  return ({ preflop: 'До флопа', flop: 'Флоп', turn: 'Тёрн', river: 'Ривер', showdown: 'Вскрытие' } as Record<string, string>)[street] ?? street;
}

export function botTierLabel(difficulty: string): string {
  return ({ easy: 'Васян', medium: 'Серёга', hard: 'Мастер' } as Record<string, string>)[difficulty] ?? difficulty;
}

export function botDescription(difficulty: string): string {
  return ({
    easy: 'Играет по настроению. Может зевнуть, может поймать кураж.',
    medium: 'Считает карты, соблюдает банк и наказывает за жадность.',
    hard: 'Холодный расчёт, давление и редкие блефы. Опасный тип.',
  } as Record<string, string>)[difficulty] ?? '';
}

export function normalizeDurakRules(rules: DurakRules): DurakRules {
  return { ...rules, deckSize: rules.deckSize as 24 | 36 | 52 };
}

/**
 * Maps a point in the original scene image to a container using CSS
 * `object-fit: cover; object-position: 50% 50%` geometry.
 */
export function coverGeometry(containerW: number, containerH: number, imageW = 2688, imageH = 1512) {
  const scale = Math.max(containerW / imageW, containerH / imageH);
  const width = imageW * scale;
  const height = imageH * scale;
  return {
    scale,
    width,
    height,
    offsetX: (containerW - width) / 2,
    offsetY: (containerH - height) / 2,
  };
}

export function coverPoint(nx: number, ny: number, containerW: number, containerH: number): [number, number] {
  const geo = coverGeometry(containerW, containerH);
  return [geo.offsetX + nx * geo.width, geo.offsetY + ny * geo.height];
}

export function selectedNames(snapshot: GameSnapshot, ids: string[]): string[] {
  return snapshot.players.filter((p) => ids.includes(p.id)).map((p) => p.name);
}
