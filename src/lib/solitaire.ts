import type { Card, Suit } from './types';

/** Spider Solitaire: classic 104-card single-player patience. */
export type SpiderSuits = 1 | 2 | 4;

export interface SpiderCard extends Card {
  up: boolean;
}

export interface SpiderState {
  columns: SpiderCard[][];
  stock: SpiderCard[];
  completedSuits: Suit[];
  moves: number;
  deals: number;
  difficulty: SpiderSuits;
}

export const SPIDER_RANKS = [13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 14];

/** Ace is low here: K=13 … 2, then A=1. */
export function rankValue(rank: number): number {
  return rank === 14 ? 1 : rank;
}

function suitsFor(difficulty: SpiderSuits): Suit[] {
  if (difficulty === 1) return ['spades'];
  if (difficulty === 2) return ['spades', 'hearts'];
  return ['spades', 'hearts', 'diamonds', 'clubs'];
}

function shuffle<T>(items: T[], random: () => number): T[] {
  for (let i = items.length - 1; i > 0; i--) {
    const j = Math.floor(random() * (i + 1));
    [items[i], items[j]] = [items[j], items[i]];
  }
  return items;
}

/** Returns a fresh, shuffled deal. 10 columns: 6 cards in the first four, 5 in the rest; 50 in stock. */
export function createSpider(difficulty: SpiderSuits, random: () => number = Math.random): SpiderState {
  const suits = suitsFor(difficulty);
  const copies = 8 / suits.length;
  const cards: SpiderCard[] = [];
  for (let copy = 0; copy < copies; copy++) {
    for (const suit of suits) {
      for (const rank of SPIDER_RANKS) {
        cards.push({
          id: `sp-${copy}-${suit}-${rank}`,
          suit,
          rank,
          joker: false,
          up: false,
        });
      }
    }
  }
  shuffle(cards, random);
  const columns: SpiderCard[][] = [];
  let next = 0;
  for (let col = 0; col < 10; col++) {
    const count = col < 4 ? 6 : 5;
    const column = cards.slice(next, next + count);
    next += count;
    column[column.length - 1].up = true;
    columns.push(column);
  }
  const stock = cards.slice(next).map((card) => ({ ...card, up: false }));
  return {
    columns,
    stock,
    completedSuits: [],
    moves: 0,
    deals: 0,
    difficulty,
  };
}

export function cloneSpider(state: SpiderState): SpiderState {
  return {
    columns: state.columns.map((column) => column.map((card) => ({ ...card }))),
    stock: state.stock.map((card) => ({ ...card })),
    completedSuits: [...state.completedSuits],
    moves: state.moves,
    deals: state.deals,
    difficulty: state.difficulty,
  };
}

/** A movable block is descending by one, all face-up, and all of one suit. */
export function isMovableRun(cards: SpiderCard[]): boolean {
  if (cards.length === 0) return false;
  for (let i = 0; i < cards.length; i++) {
    if (!cards[i].up) return false;
    if (i > 0) {
      if (cards[i].suit !== cards[i - 1].suit) return false;
      if (rankValue(cards[i].rank) !== rankValue(cards[i - 1].rank) - 1) return false;
    }
  }
  return true;
}

/** Index is the start of the picked-up block in the column (top = index 0). */
export function canPick(state: SpiderState, col: number, index: number): boolean {
  const column = state.columns[col];
  if (!column || index < 0 || index >= column.length) return false;
  if (!column[index].up) return false;
  return isMovableRun(column.slice(index));
}

/** Empty columns accept anything; otherwise only onto the next higher rank. */
export function canDropOnRun(run: SpiderCard[], targetTop: SpiderCard | undefined): boolean {
  if (!isMovableRun(run)) return false;
  if (!targetTop) return true;
  return rankValue(targetTop.rank) === rankValue(run[0].rank) + 1;
}

export function canMove(state: SpiderState, fromCol: number, index: number, toCol: number): boolean {
  if (fromCol === toCol) return false;
  const from = state.columns[fromCol];
  const to = state.columns[toCol];
  if (!from || !to || index < 0 || index >= from.length) return false;
  if (!from[index].up) return false;
  const run = from.slice(index);
  return canDropOnRun(run, to[to.length - 1]);
}

function flipExposed(column: SpiderCard[]) {
  if (column.length > 0) {
    const card = column[column.length - 1];
    if (!card.up) card.up = true;
  }
}

/** Removes every finished K→A same-suit run visible at the bottom of a column. */
function clearCompleted(state: SpiderState, col: number): number {
  let removed = 0;
  const column = state.columns[col];
  while (column.length >= 13) {
    const run = column.slice(-13);
    if (!run.every((c) => c.up)) break;
    const suit = run[0].suit;
    let ok = true;
    for (let i = 0; i < 13; i++) {
      if (run[i].suit !== suit || rankValue(run[i].rank) !== 13 - i) {
        ok = false;
        break;
      }
    }
    if (!ok) break;
    column.splice(column.length - 13, 13);
    state.completedSuits.push(suit);
    removed++;
    flipExposed(column);
  }
  return removed;
}

/**
 * Moves the picked-up block. Mutates the state on success; returns false and
 * leaves it untouched when the move is illegal.
 */
export function moveRun(state: SpiderState, fromCol: number, index: number, toCol: number): boolean {
  if (!canMove(state, fromCol, index, toCol)) return false;
  const source = state.columns[fromCol];
  const target = state.columns[toCol];
  const run = source.splice(index);
  target.push(...run);
  flipExposed(source);
  clearCompleted(state, toCol);
  state.moves += 1;
  return true;
}

/** Classic rule: a new row can only be dealt when no column is empty. */
export function canDeal(state: SpiderState): boolean {
  return state.stock.length >= 10 && state.columns.every((column) => column.length > 0);
}

export function hasEmptyColumn(state: SpiderState): boolean {
  return state.columns.some((column) => column.length === 0);
}

/** Deals one face-up card to every column. Mutates on success. */
export function dealStock(state: SpiderState): boolean {
  if (!canDeal(state)) return false;
  for (let col = 0; col < 10; col++) {
    const card = state.stock.pop();
    if (!card) return false;
    card.up = true;
    state.columns[col].push(card);
  }
  for (let col = 0; col < 10; col++) clearCompleted(state, col);
  state.deals += 1;
  state.moves += 1;
  return true;
}

export function isWon(state: SpiderState): boolean {
  return state.completedSuits.length >= 8;
}

/** True when at least one legal move or stock deal remains. */
export function hasAnyMove(state: SpiderState): boolean {
  if (canDeal(state)) return true;
  for (let from = 0; from < state.columns.length; from++) {
    const column = state.columns[from];
    for (let index = 0; index < column.length; index++) {
      if (!column[index].up) continue;
      const run = column.slice(index);
      if (!isMovableRun(run)) continue;
      for (let to = 0; to < state.columns.length; to++) {
        if (to === from) continue;
        const target = state.columns[to];
        if (canDropOnRun(run, target[target.length - 1])) return true;
      }
    }
  }
  return false;
}
