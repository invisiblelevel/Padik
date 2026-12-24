import { ACHIEVEMENTS, ACHIEVEMENT_BY_ID, type AchievementDef, type AchievementMetric } from './achievements';
import type { GameSnapshot } from './types';

const STORAGE_KEY = 'padik.profile.v1';

export interface RewardSummary {
  mode: 'durak' | 'poker';
  win: boolean;
  pagonWin: boolean;
  pagonAgainst: boolean;
  streak: number;
  gameCoins: number;
  achievementCoins: number;
  totalCoins: number;
  unlocked: string[];
}

function numberOr(value: unknown, fallback = 0): number {
  return typeof value === 'number' && Number.isFinite(value) ? Math.max(0, Math.floor(value)) : fallback;
}

class ProfileState {
  coins = $state(0);
  games = $state(0);
  wins = $state(0);
  losses = $state(0);
  durakGames = $state(0);
  durakWins = $state(0);
  pokerGames = $state(0);
  pokerWins = $state(0);
  currentStreak = $state(0);
  bestStreak = $state(0);
  hardWins = $state(0);
  bigHardWins = $state(0);
  pagonWins = $state(0);
  pagonAgainst = $state(0);
  pokerAllInWins = $state(0);
  maxCoins = $state(0);
  unlocked = $state<string[]>([]);
  unlockedAt = $state<Record<string, string>>({});

  constructor() {
    this.load();
  }

  private load() {
    if (typeof window === 'undefined') return;
    try {
      const raw = window.localStorage.getItem(STORAGE_KEY);
      if (!raw) return;
      const saved = JSON.parse(raw) as Record<string, unknown>;
      this.coins = numberOr(saved.coins);
      this.games = numberOr(saved.games);
      this.wins = numberOr(saved.wins);
      this.losses = numberOr(saved.losses);
      this.durakGames = numberOr(saved.durakGames);
      this.durakWins = numberOr(saved.durakWins);
      this.pokerGames = numberOr(saved.pokerGames);
      this.pokerWins = numberOr(saved.pokerWins);
      this.currentStreak = numberOr(saved.currentStreak);
      this.bestStreak = numberOr(saved.bestStreak);
      this.hardWins = numberOr(saved.hardWins);
      this.bigHardWins = numberOr(saved.bigHardWins);
      this.pagonWins = numberOr(saved.pagonWins);
      this.pagonAgainst = numberOr(saved.pagonAgainst);
      this.pokerAllInWins = numberOr(saved.pokerAllInWins);
      this.maxCoins = Math.max(numberOr(saved.maxCoins), this.coins);
      this.unlocked = Array.isArray(saved.unlocked)
        ? saved.unlocked.filter((id): id is string => typeof id === 'string' && id in ACHIEVEMENT_BY_ID)
        : [];
      if (saved.unlockedAt && typeof saved.unlockedAt === 'object') {
        this.unlockedAt = { ...(saved.unlockedAt as Record<string, string>) };
      }
    } catch {
      // A broken profile must never block the game; start a fresh notebook.
    }
  }

  private save() {
    if (typeof window === 'undefined') return;
    try {
      window.localStorage.setItem(STORAGE_KEY, JSON.stringify({
        coins: this.coins,
        games: this.games,
        wins: this.wins,
        losses: this.losses,
        durakGames: this.durakGames,
        durakWins: this.durakWins,
        pokerGames: this.pokerGames,
        pokerWins: this.pokerWins,
        currentStreak: this.currentStreak,
        bestStreak: this.bestStreak,
        hardWins: this.hardWins,
        bigHardWins: this.bigHardWins,
        pagonWins: this.pagonWins,
        pagonAgainst: this.pagonAgainst,
        pokerAllInWins: this.pokerAllInWins,
        maxCoins: this.maxCoins,
        unlocked: this.unlocked,
        unlockedAt: this.unlockedAt,
      }));
    } catch {
      // Private mode / restricted storage: progress lives for this run only.
    }
  }

  metricValue(metric: AchievementMetric): number {
    switch (metric) {
      case 'hardWins': return this.hardWins;
      case 'bestStreak': return this.bestStreak;
      case 'pagonWins': return this.pagonWins;
      case 'wins': return this.wins;
      case 'pokerWins': return this.pokerWins;
      case 'durakGames': return this.durakGames;
      case 'losses': return this.losses;
      case 'bigHardWins': return this.bigHardWins;
      case 'pokerAllInWins': return this.pokerAllInWins;
      case 'maxCoins': return this.maxCoins;
    }
  }

  progress(def: AchievementDef): number {
    return Math.min(def.target, this.metricValue(def.metric));
  }

  progressFraction(def: AchievementDef): number {
    return Math.min(1, this.metricValue(def.metric) / def.target);
  }

  isUnlocked(id: string): boolean {
    return this.unlocked.includes(id);
  }

  /** Called once when a game reaches the finished phase. */
  settleGame(snap: GameSnapshot, options: { sawAllIn?: boolean } = {}): RewardSummary {
    const isDurak = snap.mode === 'durak';
    const viewer = snap.viewerId;
    const win = snap.winnerIds.includes(viewer);
    const loss = !win;
    const hardCount = snap.players.filter((p) => p.name.startsWith('Мастер')).length;
    const pagonWin = isDurak && win && snap.pagonBy.includes(viewer);
    const pagonAgainst = isDurak && loss && snap.loserId === viewer && snap.pagonBy.length > 0;

    this.games += 1;
    if (win) {
      this.wins += 1;
      this.currentStreak += 1;
      this.bestStreak = Math.max(this.bestStreak, this.currentStreak);
    } else {
      this.losses += 1;
      this.currentStreak = 0;
    }
    if (isDurak) {
      this.durakGames += 1;
      if (win) this.durakWins += 1;
    } else {
      this.pokerGames += 1;
      if (win) this.pokerWins += 1;
    }
    if (win && hardCount >= 1) this.hardWins += 1;
    if (win && snap.players.length >= 4 && hardCount >= 2) this.bigHardWins += 1;
    if (pagonWin) this.pagonWins += 1;
    if (pagonAgainst) this.pagonAgainst += 1;
    if (!isDurak && win && options.sawAllIn) this.pokerAllInWins += 1;

    let gameCoins = 0;
    if (win) {
      // In-game "yard rubles": a base win reward, a bonus for every Master
      // at the table, a small streak bonus and a little extra for a pagon.
      gameCoins = (isDurak ? 120 : 150) + hardCount * 80 + (pagonWin ? 60 : 0) + Math.min(Math.max(this.currentStreak - 1, 0), 10) * 15;
      this.coins += gameCoins;
    }
    this.maxCoins = Math.max(this.maxCoins, this.coins);

    const unlocked: string[] = [];
    let achievementCoins = 0;
    let again = true;
    while (again) {
      again = false;
      for (const def of ACHIEVEMENTS) {
        if (this.unlocked.includes(def.id)) continue;
        if (this.metricValue(def.metric) < def.target) continue;
        this.unlocked.push(def.id);
        this.unlockedAt[def.id] = new Date().toISOString();
        this.coins += def.reward;
        achievementCoins += def.reward;
        this.maxCoins = Math.max(this.maxCoins, this.coins);
        unlocked.push(def.id);
        again = true;
      }
    }
    this.save();
    return {
      mode: snap.mode,
      win,
      pagonWin,
      pagonAgainst,
      streak: this.currentStreak,
      gameCoins,
      achievementCoins,
      totalCoins: gameCoins + achievementCoins,
      unlocked,
    };
  }
}

export const profile = new ProfileState();
