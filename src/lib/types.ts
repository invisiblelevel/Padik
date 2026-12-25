export type GameMode = 'durak' | 'poker';
export type Suit = 'clubs' | 'diamonds' | 'hearts' | 'spades';
export type BotDifficulty = 'easy' | 'medium' | 'hard';

export interface Card {
  id: string;
  suit: Suit;
  rank: number;
  joker: boolean;
}

export interface BotConfig {
  difficulty: BotDifficulty;
  adaptive: boolean;
  luckJitter: number;
  bluffBias: number;
}

export interface DurakRules {
  deckSize: 24 | 36 | 52;
  maxPlayers: number;
  transferable: boolean;
  allowDraw: boolean;
}

export interface PokerRules {
  startingStack: number;
  smallBlind: number;
  maxPlayers: number;
  blindIncreaseEvery: number;
}

export interface RoomConfig {
  luckPercent: number;
  durakRules?: DurakRules | null;
  pokerRules?: PokerRules | null;
}

export type FeedKind = 'info' | 'action' | 'luck' | 'win';

export interface FeedEntry {
  id: number;
  text: string;
  kind: FeedKind;
}

export interface TablePair {
  attack: Card;
  defense: Card | null;
}

export interface PlayerPublic {
  id: string;
  name: string;
  isBot: boolean;
  connected: boolean;
  cardCount: number;
  stack: number | null;
  currentBet: number;
  folded: boolean;
  allIn: boolean;
  isDealer: boolean;
  isSmallBlind: boolean;
  isBigBlind: boolean;
  lastAction: string | null;
  eliminated: boolean;
}

export interface PokerPublic {
  street: string;
  community: Card[];
  pot: number;
  currentBet: number;
  minRaise: number;
  dealerId: string | null;
  smallBlind: number;
  bigBlind: number;
  handNo: number;
  toCall: number;
  canCheck: boolean;
  minRaiseTo: number;
  maxRaiseTo: number;
  handResult: string | null;
  handResultEn: string | null;
  handWinners: string[];
  handPot: number;
}

export interface RevealedHand {
  playerId: string;
  cards: Card[];
}

export interface BanterLine {
  id: number;
  botId: string;
  trigger: string;
  textRu: string;
  textEn: string;
}

export interface GameSnapshot {
  roomId: string;
  mode: GameMode;
  phase: 'lobby' | 'playing' | 'hand_over' | 'finished';
  viewerId: string;
  config: RoomConfig;
  trump: Suit | null;
  trumpCard: Card | null;
  deckCount: number;
  attackerId: string | null;
  defenderId: string | null;
  turnId: string | null;
  passedIds: string[];
  tablePairs: TablePair[];
  players: PlayerPublic[];
  myHand: Card[];
  winnerIds: string[];
  loserId: string | null;
  lastEvent: string | null;
  feed: FeedEntry[];
  poker: PokerPublic | null;
  revealedHands: RevealedHand[];
  luckyIds: string[];
  banter: BanterLine | null;
  pagonBy: string[];
  maxAttackSlots: number;
}

export type ClientCommand =
  | { type: 'add_bot'; difficulty: BotDifficulty; adaptive?: boolean; luckJitter?: number }
  | { type: 'start_game' }
  | { type: 'rematch' }
  | { type: 'next_hand' }
  | { type: 'durak_attack'; cardIds: string[] }
  | { type: 'durak_defend'; pairIndex: number; cardId: string }
  | { type: 'durak_transfer'; cardId: string }
  | { type: 'durak_pass' }
  | { type: 'durak_take' }
  | { type: 'poker_action'; action: 'fold' | 'check' | 'call' | 'raise'; amount?: number };

export interface LanInfo {
  hostId: string;
  roomId: string;
  port: number;
  addresses: string[];
  primaryAddress: string;
  mode: GameMode;
}

export interface LanStartResult {
  info: LanInfo;
  snapshot: GameSnapshot;
}

export type ClientPacket =
  | { type: 'hello'; name: string; reconnect_token?: string | null }
  | { type: 'action'; action: ClientCommand }
  | { type: 'ping' };

export type ServerPacket =
  | { type: 'welcome'; playerId: string; reconnectToken: string; snapshot: GameSnapshot }
  | { type: 'snapshot'; snapshot: GameSnapshot }
  | { type: 'error'; message: string }
  | { type: 'pong' }
  | { type: 'closed'; reason: string };
