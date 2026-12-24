import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  ClientCommand,
  GameMode,
  GameSnapshot,
  LanInfo,
  LanStartResult,
  RoomConfig,
  ServerPacket,
} from './types';

export const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
export const DEFAULT_PORT = 47321;

export function errorText(error: unknown): string {
  if (typeof error === 'string') return error;
  if (error instanceof Error) return error.message;
  if (error && typeof error === 'object' && 'message' in error) {
    return String((error as { message?: unknown }).message ?? error);
  }
  try {
    return JSON.stringify(error);
  } catch {
    return 'Что-то пошло не так';
  }
}

export async function createGame(mode: GameMode, playerName: string, config: RoomConfig): Promise<GameSnapshot> {
  return invoke<GameSnapshot>('padik_create_game', { mode, playerName, config });
}

export async function sendCommand(command: ClientCommand): Promise<GameSnapshot> {
  return invoke<GameSnapshot>('padik_command', { command });
}

export async function getSession(): Promise<GameSnapshot | null> {
  return invoke<GameSnapshot | null>('padik_session');
}

export async function leaveLocalSession(): Promise<void> {
  await invoke('padik_leave');
}

export async function lanStartHost(mode: GameMode, playerName: string, config: RoomConfig): Promise<LanStartResult> {
  return invoke<LanStartResult>('lan_start_host', { mode, playerName, config });
}

export async function lanSendCommand(command: ClientCommand): Promise<GameSnapshot> {
  return invoke<GameSnapshot>('lan_command', { command });
}

export async function lanStopHost(): Promise<void> {
  await invoke('lan_stop_host');
}

export async function lanGetSnapshot(): Promise<GameSnapshot | null> {
  return invoke<GameSnapshot | null>('lan_host_snapshot');
}

export async function onTauriSnapshot(handler: (snapshot: GameSnapshot) => void): Promise<UnlistenFn> {
  if (!inTauri) return () => {};
  return listen<GameSnapshot>('padik-snapshot', (event) => handler(event.payload));
}

export async function onTauriHostClosed(handler: () => void): Promise<UnlistenFn> {
  if (!inTauri) return () => {};
  return listen('padik-host-closed', () => handler());
}

export function normalizeAddress(raw: string): string | null {
  let value = raw.trim();
  if (!value) return null;
  value = value.replace(/^padik:\/\//i, '').replace(/^https?:\/\//i, '').replace(/^ws:\/\//i, '');
  value = value.replace(/\/+$/g, '');
  if (!value || value.includes('/') || /\s/.test(value)) return null;
  if (!/^[a-zA-Z0-9.\-:[\]]+$/.test(value)) return null;
  const hasPort = /:\d+$/.test(value) && !value.startsWith('[') ? true : /^\[[^\]]+\]:\d+$/.test(value);
  if (!hasPort) value = `${value}:${DEFAULT_PORT}`;
  return `ws://${value}`;
}

export function addressLabel(info: LanInfo): string {
  return `${info.primaryAddress}:${info.port}`;
}

export interface LanClientCallbacks {
  onSnapshot: (snapshot: GameSnapshot) => void;
  onError: (message: string) => void;
  onStatus: (status: 'online' | 'reconnecting' | 'offline') => void;
  onClosed: (reason: string) => void;
}

export class LanClient {
  private ws: WebSocket | null = null;
  private url = '';
  private name = '';
  private reconnectToken: string | null = null;
  private playerId = '';
  private closing = false;
  private handshake = false;
  private welcomed = false;
  private pingTimer: number | null = null;
  private reconnectTimer: number | null = null;
  private attempts = 0;
  private resolveConnect: ((snapshot: GameSnapshot) => void) | null = null;
  private rejectConnect: ((error: Error) => void) | null = null;

  constructor(private readonly callbacks: LanClientCallbacks) {}

  connect(address: string, name: string): Promise<GameSnapshot> {
    const url = normalizeAddress(address);
    if (!url) return Promise.reject(new Error('Адрес непонятный. Пример: 192.168.1.25:47321'));
    this.url = url;
    this.name = name.trim() || 'Гость';
    this.closing = false;
    this.attempts = 0;
    this.reconnectToken = null;
    this.welcomed = false;
    return new Promise<GameSnapshot>((resolve, reject) => {
      this.resolveConnect = resolve;
      this.rejectConnect = reject;
      this.openSocket();
    });
  }

  private openSocket() {
    this.callbacks.onStatus(this.attempts > 0 ? 'reconnecting' : 'online');
    this.handshake = true;
    let socket: WebSocket;
    try {
      socket = new WebSocket(this.url);
    } catch {
      this.fail(new Error('Не удалось открыть сетевое соединение.'));
      return;
    }
    this.ws = socket;

    socket.onopen = () => {
      if (socket !== this.ws) return;
      socket.send(
        JSON.stringify({
          type: 'hello',
          name: this.name,
          reconnect_token: this.reconnectToken,
        }),
      );
    };

    socket.onmessage = (event) => {
      if (socket !== this.ws) return;
      let packet: ServerPacket;
      try {
        packet = JSON.parse(String(event.data)) as ServerPacket;
      } catch {
        return;
      }
      this.handlePacket(packet);
    };

    socket.onerror = () => {
      // `onclose` always follows and contains the recovery logic.
    };

    socket.onclose = () => {
      if (socket !== this.ws) return;
      this.ws = null;
      this.stopPing();
      if (this.closing) return;
      if (this.handshake) {
        this.handshake = false;
        if (!this.welcomed) {
          this.fail(new Error('Не получилось достучаться до стола. Проверь адрес и Wi-Fi.'));
        } else {
          this.scheduleReconnect();
        }
        return;
      }
      this.scheduleReconnect();
    };
  }

  private handlePacket(packet: ServerPacket) {
    switch (packet.type) {
      case 'welcome': {
        this.handshake = false;
        this.welcomed = true;
        this.playerId = packet.playerId;
        this.reconnectToken = packet.reconnectToken;
        this.attempts = 0;
        this.callbacks.onStatus('online');
        const resolve = this.resolveConnect;
        this.resolveConnect = null;
        this.rejectConnect = null;
        if (resolve) resolve(packet.snapshot);
        else this.callbacks.onSnapshot(packet.snapshot);
        break;
      }
      case 'snapshot':
        this.callbacks.onSnapshot(packet.snapshot);
        break;
      case 'error':
        if (this.handshake) {
          this.handshake = false;
          this.closing = true;
          this.fail(new Error(packet.message));
          this.ws?.close();
        } else {
          this.callbacks.onError(packet.message);
        }
        break;
      case 'closed':
        this.closing = true;
        this.stopPing();
        this.callbacks.onClosed(packet.reason || 'Хозяин закрыл стол.');
        this.ws?.close();
        break;
      case 'pong':
        break;
    }
  }

  private fail(error: Error) {
    const reject = this.rejectConnect;
    this.resolveConnect = null;
    this.rejectConnect = null;
    if (reject) reject(error);
    else this.callbacks.onClosed(error.message);
  }

  private scheduleReconnect() {
    if (this.closing) return;
    if (this.attempts >= 3) {
      this.closing = true;
      this.callbacks.onStatus('offline');
      this.callbacks.onClosed('Связь со столом потеряна. Если хозяин ещё в сети — зайди заново по адресу.');
      return;
    }
    this.attempts += 1;
    this.callbacks.onStatus('reconnecting');
    const delay = [700, 1600, 3000][this.attempts - 1] ?? 3000;
    this.reconnectTimer = window.setTimeout(() => this.openSocket(), delay);
  }

  private startPing() {
    this.stopPing();
    this.pingTimer = window.setInterval(() => {
      if (this.ws?.readyState === WebSocket.OPEN) {
        this.ws.send(JSON.stringify({ type: 'ping' }));
      }
    }, 14000);
  }

  private stopPing() {
    if (this.pingTimer !== null) {
      window.clearInterval(this.pingTimer);
      this.pingTimer = null;
    }
  }

  sendAction(action: ClientCommand): boolean {
    if (this.ws?.readyState !== WebSocket.OPEN || this.handshake) {
      return false;
    }
    this.ws.send(JSON.stringify({ type: 'action', action }));
    return true;
  }

  close() {
    this.closing = true;
    this.handshake = false;
    this.stopPing();
    if (this.reconnectTimer !== null) {
      window.clearTimeout(this.reconnectTimer);
      this.reconnectTimer = null;
    }
    if (this.ws) {
      try {
        this.ws.close(1000);
      } catch {
        // ignore
      }
      this.ws = null;
    }
  }
}
