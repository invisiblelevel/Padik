import {
  LanClient,
  createGame,
  errorText,
  inTauri,
  lanSendCommand,
  lanStartHost,
  lanStopHost,
  leaveLocalSession,
  onTauriSnapshot,
  sendCommand as invokeCommand,
} from './api';
import { playSound, setSoundEnabled, type SoundName } from './sound';
import type { BotDifficulty, ClientCommand, FeedEntry, GameMode, GameSnapshot, LanInfo, RoomConfig } from './types';
import { detectLanguage, localizeError, type Lang, type LocaleMode } from './i18n';
import { isTableName, randomTableName, type TableName, type TableTheme } from './tables';
import { profile, type RewardSummary } from './profile.svelte';

export type Screen = 'menu' | 'picker' | 'lobby' | 'table' | 'solitaire';
export type SessionKind = 'offline' | 'lan_host' | 'lan_client' | null;
export type NetTab = 'bots' | 'host' | 'join';
export type ConnectionStatus = 'online' | 'reconnecting' | 'offline';
export type RulesTab = 'durak' | 'poker' | 'luck' | 'network';

export interface ToastState {
  id: number;
  text: string;
  kind: 'error' | 'info' | 'success' | 'luck';
}

const STORAGE_NAME = 'padik.playerName';
const STORAGE_SOUND = 'padik.sound';
const STORAGE_SETTINGS = 'padik.settings.v1';
const STORAGE_LAST_TABLE = 'padik.lastTable';
const DEFAULT_NAMES: Record<Lang, string> = { ru: 'Бродяга', en: 'Brod' };

interface StoredSettings {
  uiScale?: number;
  cardScale?: number;
  localeMode?: LocaleMode;
  tableTheme?: TableTheme;
  botBanterEnabled?: boolean;
  musicEnabled?: boolean;
  musicVolume?: number;
  soundOn?: boolean;
}

function loadSetting(key: string): string | null {
  if (typeof window === 'undefined') return null;
  try {
    return window.localStorage.getItem(key);
  } catch {
    return null;
  }
}

function saveSetting(key: string, value: string) {
  if (typeof window === 'undefined') return;
  try {
    window.localStorage.setItem(key, value);
  } catch {
    // private mode / restricted webview: settings just won't persist
  }
}

function clampNumber(value: unknown, min: number, max: number, fallback: number): number {
  return typeof value === 'number' && Number.isFinite(value)
    ? Math.min(max, Math.max(min, value))
    : fallback;
}

class AppState {
  screen = $state<Screen>('menu');
  snapshot = $state<GameSnapshot | null>(null);
  selfId = $state('');
  kind = $state<SessionKind>(null);
  lanInfo = $state<LanInfo | null>(null);
  connection = $state<ConnectionStatus>('online');
  netTab = $state<NetTab>('bots');
  pickerMode = $state<GameMode>('durak');
  playerName = $state('Бродяга');
  soundOn = $state(true);
  language = $state<Lang>('ru');
  uiScale = $state(100);
  cardScale = $state(100);
  localeMode = $state<LocaleMode>('auto');
  tableTheme = $state<TableTheme>('random');
  activeTableTheme = $state<TableName>('windowsill');
  botBanterEnabled = $state(true);
  musicEnabled = $state(true);
  musicVolume = $state(55);
  settingsOpen = $state(false);
  aboutOpen = $state(false);
  aboutView = $state<'about' | 'support'>('about');
  profileOpen = $state(false);
  lastReward = $state<RewardSummary | null>(null);
  rulesOpen = $state(false);
  rulesTab = $state<RulesTab>('durak');
  toast = $state<ToastState | null>(null);
  busy = $state(false);
  leaving = $state(false);

  private lastFeedId = 0;
  private toastSeq = 0;
  private toastTimer: ReturnType<typeof setTimeout> | null = null;
  private client: LanClient | null = null;
  private initialized = false;
  private unlistenSnapshot: (() => void) | null = null;
  private lastShownTable: TableName | null = null;
  private lastRoomId: string | null = null;
  private lastPhase: string | null = null;
  private sawAllInGame = false;

  constructor() {
    let stored: StoredSettings = {};
    try {
      stored = JSON.parse(loadSetting(STORAGE_SETTINGS) ?? '{}') as StoredSettings;
    } catch {
      stored = {};
    }
    this.uiScale = clampNumber(stored.uiScale, 80, 140, 100);
    this.cardScale = clampNumber(stored.cardScale, 80, 150, 100);
    this.localeMode = stored.localeMode === 'ru' || stored.localeMode === 'en' ? stored.localeMode : 'auto';
    this.tableTheme = stored.tableTheme === 'random' || isTableName(stored.tableTheme) ? stored.tableTheme : 'random';
    this.botBanterEnabled = stored.botBanterEnabled !== false;
    this.musicEnabled = stored.musicEnabled !== false;
    this.musicVolume = clampNumber(stored.musicVolume, 0, 100, 55);
    if (typeof stored.soundOn === 'boolean') this.soundOn = stored.soundOn;
    else if (loadSetting(STORAGE_SOUND) === '0') this.soundOn = false;
    const systemLanguage = typeof navigator !== 'undefined' ? navigator.language : 'en';
    this.language = detectLanguage(this.localeMode, systemLanguage);
    const savedName = loadSetting(STORAGE_NAME);
    if (savedName && savedName.trim()) this.playerName = savedName.slice(0, 20);
    else this.playerName = DEFAULT_NAMES[this.language];
    const savedTable = loadSetting(STORAGE_LAST_TABLE);
    this.lastShownTable = isTableName(savedTable) ? savedTable : null;
    this.activeTableTheme = this.tableTheme === 'random'
      ? randomTableName(this.lastShownTable)
      : this.tableTheme;
    this.lastShownTable = this.activeTableTheme;
    this.persistLastTable();
    if (typeof document !== 'undefined') document.documentElement.lang = this.language;
    setSoundEnabled(this.soundOn);
    this.syncScales();
  }

  private syncScales() {
    if (typeof document === 'undefined') return;
    const root = document.documentElement.style;
    root.setProperty('--ui-scale', String(this.uiScale / 100));
    root.setProperty('--card-scale', String(this.cardScale / 100));
    root.setProperty('--card-ratio', String(this.cardScale / this.uiScale));
  }

  private persistLastTable() {
    if (this.lastShownTable) saveSetting(STORAGE_LAST_TABLE, this.lastShownTable);
  }

  private saveSettings() {
    const payload: StoredSettings = {
      uiScale: this.uiScale,
      cardScale: this.cardScale,
      localeMode: this.localeMode,
      tableTheme: this.tableTheme,
      botBanterEnabled: this.botBanterEnabled,
      musicEnabled: this.musicEnabled,
      musicVolume: this.musicVolume,
      soundOn: this.soundOn,
    };
    saveSetting(STORAGE_SETTINGS, JSON.stringify(payload));
    saveSetting(STORAGE_SOUND, this.soundOn ? '1' : '0');
  }

  private pickTableForNewGame() {
    if (this.tableTheme === 'random') {
      this.activeTableTheme = randomTableName(this.lastShownTable);
    } else {
      this.activeTableTheme = this.tableTheme;
    }
    this.lastShownTable = this.activeTableTheme;
    this.persistLastTable();
  }

  async init() {
    if (this.initialized) return;
    this.initialized = true;
    if (inTauri) {
      try {
        this.unlistenSnapshot = await onTauriSnapshot((snap) => this.handleHostEvent(snap));
      } catch {
        this.unlistenSnapshot = null;
      }
    }
  }

  openSettings() {
    this.settingsOpen = true;
    playSound('click');
  }

  closeSettings() {
    this.settingsOpen = false;
  }

  openAbout(view: 'about' | 'support' = 'about') {
    this.aboutView = view;
    this.aboutOpen = true;
    playSound('click');
  }

  closeAbout() {
    this.aboutOpen = false;
  }

  setAboutView(view: 'about' | 'support') {
    this.aboutView = view;
    playSound('click');
  }

  openProfile() {
    this.profileOpen = true;
    playSound('click');
  }

  closeProfile() {
    this.profileOpen = false;
  }

  setUiScale(value: number) {
    this.uiScale = clampNumber(value, 80, 140, 100);
    this.syncScales();
    this.saveSettings();
  }

  setCardScale(value: number) {
    this.cardScale = clampNumber(value, 80, 150, 100);
    this.syncScales();
    this.saveSettings();
  }

  setLocaleMode(mode: LocaleMode) {
    const previousDefault = DEFAULT_NAMES[this.language];
    this.localeMode = mode;
    const next = detectLanguage(mode, typeof navigator !== 'undefined' ? navigator.language : 'en');
    if (this.playerName === previousDefault) this.playerName = DEFAULT_NAMES[next];
    this.language = next;
    if (typeof document !== 'undefined') document.documentElement.lang = next;
    this.saveSettings();
  }

  setTableTheme(theme: TableTheme) {
    this.tableTheme = theme;
    // The choice applies immediately, including to a table already on screen.
    this.activeTableTheme = theme === 'random'
      ? randomTableName(this.lastShownTable)
      : theme;
    this.lastShownTable = this.activeTableTheme;
    this.persistLastTable();
    this.saveSettings();
  }

  setBotBanterEnabled(enabled: boolean) {
    this.botBanterEnabled = enabled;
    this.saveSettings();
  }

  setMusicEnabled(enabled: boolean) {
    this.musicEnabled = enabled;
    this.saveSettings();
  }

  setMusicVolume(value: number) {
    this.musicVolume = clampNumber(value, 0, 100, 55);
    this.saveSettings();
  }

  toggleMusic() {
    this.setMusicEnabled(!this.musicEnabled);
    if (this.musicEnabled) playSound('click');
  }

  private handleHostEvent(snap: GameSnapshot) {
    if (this.kind !== 'lan_host' || !this.snapshot) return;
    if (snap.roomId !== this.snapshot.roomId || snap.viewerId !== this.selfId) return;
    this.applySnapshot(snap);
  }

  private resetFeedTracking() {
    this.lastFeedId = 0;
  }

  private soundForEntries(entries: FeedEntry[], snap: GameSnapshot) {
    let sound: SoundName | null = null;
    if (snap.phase === 'finished' && entries.some((e) => e.kind === 'win')) {
      if (snap.mode === 'durak') sound = snap.loserId === this.selfId ? 'lose' : 'win';
      else sound = snap.winnerIds.includes(this.selfId) ? 'win' : 'lose';
    } else if (entries.some((e) => e.kind === 'luck')) {
      sound = 'luck';
    } else if (entries.some((e) => e.kind === 'win')) {
      sound = 'chip';
    } else if (entries.some((e) => e.kind === 'action')) {
      sound = snap.mode === 'poker' ? 'chip' : 'deal';
    } else if (entries.some((e) => e.kind === 'info')) {
      sound = 'deal';
    }
    if (sound) playSound(sound);
  }

  applySnapshot(snap: GameSnapshot) {
    const isNewRoom = snap.roomId !== this.lastRoomId;
    const previousPhase = this.lastPhase;
    const isRematch = !isNewRoom && this.lastPhase === 'finished' && snap.phase === 'playing';
    // In poker the host can rematch straight from the hand-over bar, so the
    // previous phase is "hand_over" rather than "finished". A rematch resets
    // the hand counter to 1, unlike "next hand", which continues the match.
    const isPokerRematch = !isNewRoom && this.lastPhase === 'hand_over' &&
      snap.phase === 'playing' && snap.mode === 'poker' &&
      snap.poker?.handNo === 1 && (this.snapshot?.poker?.handNo ?? 0) > 1;
    if (isNewRoom || isRematch || isPokerRematch) {
      this.pickTableForNewGame();
      this.lastReward = null;
      this.sawAllInGame = false;
    }
    this.lastRoomId = snap.roomId;
    this.lastPhase = snap.phase;
    this.snapshot = snap;
    this.selfId = snap.viewerId;
    this.screen = snap.phase === 'lobby' ? 'lobby' : 'table';
    if (this.kind === 'lan_client') this.busy = false;

    if (snap.mode === 'poker') {
      const me = snap.players.find((p) => p.id === snap.viewerId);
      if (me?.allIn) this.sawAllInGame = true;
    }
    // Settle exactly on the transition into "finished": rematches reset the
    // previous phase, so each completed game pays out once.
    if (snap.phase === 'finished' && previousPhase !== 'finished') {
      this.lastReward = profile.settleGame(snap, { sawAllIn: this.sawAllInGame });
    }

    const maxId = snap.feed.reduce((max, entry) => Math.max(max, entry.id), 0);
    const fresh = snap.feed.filter((entry) => entry.id > this.lastFeedId);
    if (fresh.length > 0) {
      this.lastFeedId = Math.max(this.lastFeedId, maxId);
      this.soundForEntries(fresh, snap);
    } else if (maxId < this.lastFeedId) {
      // A restarted engine starts its feed numbering from one again.
      this.lastFeedId = maxId;
    }
  }

  showToast(text: string, kind: ToastState['kind'] = 'info') {
    const id = ++this.toastSeq;
    const out = kind === 'error' ? localizeError(text, this.language) : text;
    this.toast = { id, text: out, kind };
    if (this.toastTimer) clearTimeout(this.toastTimer);
    this.toastTimer = setTimeout(() => {
      if (this.toast?.id === id) this.toast = null;
    }, 4300);
    if (kind === 'error') playSound('error');
    if (kind === 'luck') playSound('luck');
  }

  dismissToast() {
    this.toast = null;
    if (this.toastTimer) clearTimeout(this.toastTimer);
  }

  saveName(name: string) {
    const clean = name.trim().slice(0, 20) || DEFAULT_NAMES[this.language];
    this.playerName = clean;
    saveSetting(STORAGE_NAME, clean);
    return clean;
  }

  toggleSound() {
    this.soundOn = !this.soundOn;
    setSoundEnabled(this.soundOn);
    this.saveSettings();
    if (this.soundOn) playSound('click');
  }

  openPicker(tab: NetTab = 'bots', mode?: GameMode) {
    if (mode) this.pickerMode = mode;
    this.netTab = tab;
    this.screen = 'picker';
    playSound('click');
  }

  openSolitaire() {
    this.pickTableForNewGame();
    this.screen = 'solitaire';
    playSound('click');
  }

  backToMenu() {
    if (this.snapshot || this.kind) {
      void this.leaveSession();
      return;
    }
    this.screen = 'menu';
    playSound('click');
  }

  openRules(tab: RulesTab = 'durak') {
    this.rulesTab = tab;
    this.rulesOpen = true;
    playSound('click');
  }

  closeRules() {
    this.rulesOpen = false;
  }

  async createOffline(mode: GameMode, config: RoomConfig) {
    if (this.busy) return;
    this.busy = true;
    try {
      const snap = await createGame(mode, this.saveName(this.playerName), config);
      this.kind = 'offline';
      this.lanInfo = null;
      this.connection = 'online';
      this.resetFeedTracking();
      this.applySnapshot(snap);
    } catch (error) {
      this.showToast(errorText(error), 'error');
    } finally {
      this.busy = false;
    }
  }

  async createLanHost(mode: GameMode, config: RoomConfig) {
    if (this.busy) return;
    await this.init();
    this.busy = true;
    try {
      const res = await lanStartHost(mode, this.saveName(this.playerName), config);
      this.kind = 'lan_host';
      this.lanInfo = res.info;
      this.connection = 'online';
      this.resetFeedTracking();
      this.applySnapshot(res.snapshot);
    } catch (error) {
      this.showToast(errorText(error), 'error');
    } finally {
      this.busy = false;
    }
  }

  async joinLan(address: string, name: string) {
    if (this.busy) return;
    this.busy = true;
    this.client?.close();
    const cleanName = this.saveName(name);
    const client = new LanClient({
      onSnapshot: (snap) => {
        if (this.kind !== 'lan_client') return;
        this.connection = 'online';
        this.applySnapshot(snap);
      },
      onError: (message) => {
        this.busy = false;
        this.showToast(message, 'error');
      },
      onStatus: (status) => {
        this.connection = status;
        if (status === 'online' && this.kind === 'lan_client') this.busy = false;
      },
      onClosed: (reason) => {
        if (this.kind !== 'lan_client') return;
        this.client = null;
        this.clearSessionState();
        this.screen = 'menu';
        this.showToast(reason, 'error');
      },
    });
    this.client = client;
    try {
      const snap = await client.connect(address, cleanName);
      this.kind = 'lan_client';
      this.lanInfo = null;
      this.connection = 'online';
      this.resetFeedTracking();
      this.applySnapshot(snap);
    } catch (error) {
      client.close();
      if (this.client === client) this.client = null;
      this.showToast(errorText(error), 'error');
    } finally {
      this.busy = false;
    }
  }

  async send(command: ClientCommand) {
    if (!this.snapshot || this.busy) return;
    if (this.kind === 'lan_client') {
      if (this.connection !== 'online' || !this.client) {
        this.showToast('Связь восстанавливается. Секунду…', 'error');
        return;
      }
      if (!this.client.sendAction(command)) {
        this.showToast('Нет связи со столом. Пробуем переподключиться…', 'error');
        return;
      }
      this.busy = true;
      window.setTimeout(() => {
        if (this.kind === 'lan_client') this.busy = false;
      }, 1600);
      return;
    }
    this.busy = true;
    try {
      const snap = this.kind === 'lan_host' ? await lanSendCommand(command) : await invokeCommand(command);
      this.applySnapshot(snap);
    } catch (error) {
      this.showToast(errorText(error), 'error');
    } finally {
      this.busy = false;
    }
  }

  async addBot(difficulty: BotDifficulty, adaptive: boolean) {
    await this.send({ type: 'add_bot', difficulty, adaptive });
  }

  async startGame() {
    await this.send({ type: 'start_game' });
  }

  async rematch() {
    await this.send({ type: 'rematch' });
  }

  async nextHand() {
    await this.send({ type: 'next_hand' });
  }

  private clearSessionState() {
    this.snapshot = null;
    this.selfId = '';
    this.kind = null;
    this.lanInfo = null;
    this.connection = 'online';
    this.busy = false;
    this.lastFeedId = 0;
    this.lastRoomId = null;
    this.lastPhase = null;
    this.lastReward = null;
    this.sawAllInGame = false;
  }

  async leaveSession() {
    if (this.leaving) return;
    this.leaving = true;
    const kind = this.kind;
    this.busy = false;
    try {
      if (kind === 'lan_client') {
        this.client?.close();
        this.client = null;
      } else if (kind === 'lan_host') {
        try {
          await lanStopHost();
        } catch {
          // host might already be stopped
        }
      } else if (kind === 'offline') {
        try {
          await leaveLocalSession();
        } catch {
          // nothing to release
        }
      }
    } finally {
      this.clearSessionState();
      this.screen = 'menu';
      this.leaving = false;
    }
  }

  isHost() {
    return this.kind === 'offline' || this.kind === 'lan_host';
  }

  isLan() {
    return this.kind === 'lan_host' || this.kind === 'lan_client';
  }

  currentPlayer() {
    if (!this.snapshot) return null;
    return this.snapshot.players.find((p) => p.id === this.selfId) ?? null;
  }
}

export const app = new AppState();
