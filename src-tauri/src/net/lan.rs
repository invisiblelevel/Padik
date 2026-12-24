use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tauri::{AppHandle, Emitter};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::{self, UnboundedSender};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::WebSocketStream;
use uuid::Uuid;

use super::protocol::{
    ClientCommand, ClientPacket, FeedKind, GameMode, GameSnapshot, LanInfo, RoomConfig,
    ServerPacket,
};
use crate::game_core::session::LocalSession;

const BASE_PORT: u16 = 47_321;
const PORT_TRIES: u16 = 12;
pub const SNAPSHOT_EVENT: &str = "padik-snapshot";
pub const CLOSED_EVENT: &str = "padik-host-closed";

struct ClientConn {
    tx: UnboundedSender<ServerPacket>,
    conn_id: Uuid,
    #[allow(dead_code)]
    token: String,
}

pub struct LanShared {
    pub session: LocalSession,
    clients: HashMap<String, ClientConn>,
    tokens: HashMap<String, String>,
    pub host_id: String,
}

pub struct LanHost {
    pub info: LanInfo,
    pub shared: Arc<Mutex<LanShared>>,
    pub accept_task: tauri::async_runtime::JoinHandle<()>,
}

impl std::fmt::Debug for LanHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LanHost")
            .field("port", &self.info.port)
            .field("room", &self.info.room_id)
            .finish()
    }
}

async fn bind_listener() -> Result<TcpListener, String> {
    let mut last_err = String::new();
    for offset in 0..PORT_TRIES {
        let port = BASE_PORT + offset;
        match TcpListener::bind(("0.0.0.0", port)).await {
            Ok(listener) => return Ok(listener),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(format!(
        "Не удалось занять порт для стола (пробовали {BASE_PORT}–{}): {last_err}",
        BASE_PORT + PORT_TRIES - 1
    ))
}

fn detect_addresses() -> Vec<String> {
    let mut v4: Vec<Ipv4Addr> = Vec::new();
    if let Ok(interfaces) = local_ip_address::list_afinet_netifas() {
        for (_name, ip) in interfaces {
            if let IpAddr::V4(addr) = ip {
                if !addr.is_loopback() && !addr.is_link_local() && !addr.is_unspecified() {
                    v4.push(addr);
                }
            }
        }
    }
    v4.sort_by_key(|a| {
        let o = a.octets();
        let priority = if o[0] == 192 && o[1] == 168 {
            0
        } else if o[0] == 10 {
            1
        } else if o[0] == 172 && (16..=31).contains(&o[1]) {
            2
        } else {
            3
        };
        (priority, *a)
    });
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for addr in v4 {
        let s = addr.to_string();
        if seen.insert(s.clone()) {
            out.push(s);
        }
    }
    if out.is_empty() {
        if let Ok(IpAddr::V4(addr)) = local_ip_address::local_ip() {
            if !addr.is_loopback() {
                out.push(addr.to_string());
            }
        }
    }
    if out.is_empty() {
        out.push("127.0.0.1".to_string());
    }
    out
}

pub async fn start_lan_host(
    app: AppHandle,
    mode: GameMode,
    host_name: String,
    config: RoomConfig,
) -> Result<LanHost, String> {
    let listener = bind_listener().await?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Не удалось определить порт стола: {e}"))?
        .port();
    let session = LocalSession::create(mode, host_name, config);
    let host_id = session.host_player_id.clone();
    let room_id = session.room_id.clone();
    let shared = Arc::new(Mutex::new(LanShared {
        session,
        clients: HashMap::new(),
        tokens: HashMap::new(),
        host_id: host_id.clone(),
    }));
    let accept_shared = shared.clone();
    let accept_app = app.clone();
    let accept_task = tauri::async_runtime::spawn(async move {
        accept_loop(listener, accept_shared, accept_app).await;
    });
    let addresses = detect_addresses();
    let primary_address = addresses
        .first()
        .cloned()
        .unwrap_or_else(|| "127.0.0.1".to_string());
    let info = LanInfo {
        host_id,
        room_id,
        port,
        addresses,
        primary_address,
        mode,
    };
    Ok(LanHost {
        info,
        shared,
        accept_task,
    })
}

pub fn stop_lan_host(host: LanHost) {
    host.accept_task.abort();
    let mut messages = Vec::new();
    {
        let mut sh = match host.shared.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        for (_pid, conn) in sh.clients.drain() {
            messages.push((conn.tx, ServerPacket::Closed {
                reason: "Хозяин закрыл стол.".to_string(),
            }));
        }
        sh.tokens.clear();
    }
    for (tx, packet) in messages {
        let _ = tx.send(packet);
    }
}

async fn accept_loop(listener: TcpListener, shared: Arc<Mutex<LanShared>>, app: AppHandle) {
    loop {
        match listener.accept().await {
            Ok((stream, _peer)) => {
                let s = shared.clone();
                let a = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = handle_socket(stream, s, a).await {
                        log::debug!("LAN client disconnected: {e}");
                    }
                });
            }
            Err(e) => {
                log::warn!("LAN accept failed: {e}");
                tokio::time::sleep(Duration::from_millis(150)).await;
            }
        }
    }
}

fn text_msg<T: serde::Serialize>(packet: &T) -> Option<Message> {
    serde_json::to_string(packet)
        .ok()
        .map(|s| Message::Text(s.into()))
}

async fn send_direct(
    ws: &mut WebSocketStream<TcpStream>,
    packet: &ServerPacket,
) -> Result<(), String> {
    let msg = text_msg(packet).ok_or("Не удалось собрать пакет")?;
    ws.send(msg)
        .await
        .map_err(|e| format!("Ошибка отправки: {e}"))
}

async fn handle_socket(
    stream: TcpStream,
    shared: Arc<Mutex<LanShared>>,
    app: AppHandle,
) -> Result<(), String> {
    let mut ws = tokio_tungstenite::accept_async(stream)
        .await
        .map_err(|e| format!("WebSocket handshake failed: {e}"))?;

    // The first packet must be "hello".
    let first = tokio::time::timeout(Duration::from_secs(10), ws.next()).await;
    let Some(Some(Ok(Message::Text(first_text)))) = first.ok() else {
        let _ = send_direct(
            &mut ws,
            &ServerPacket::Error {
                message: "Сначала представься (hello).".into(),
            },
        )
        .await;
        return Ok(());
    };
    let hello: ClientPacket = match serde_json::from_str(first_text.as_str()) {
        Ok(packet) => packet,
        Err(_) => {
            let _ = send_direct(
                &mut ws,
                &ServerPacket::Error {
                    message: "Некорректный формат приветствия.".into(),
                },
            )
            .await;
            return Ok(());
        }
    };
    let ClientPacket::Hello {
        name,
        reconnect_token,
    } = hello
    else {
        let _ = send_direct(
            &mut ws,
            &ServerPacket::Error {
                message: "Сначала отправь hello с позывным.".into(),
            },
        )
        .await;
        return Ok(());
    };

    let conn_id = Uuid::new_v4();
    let (tx, mut rx) = mpsc::unbounded_channel::<ServerPacket>();
    let registration = register_hello(&shared, &name, reconnect_token.as_deref(), tx.clone(), conn_id);
    let (player_id, token, snapshot) = match registration {
        Ok(v) => v,
        Err(message) => {
            let _ = send_direct(&mut ws, &ServerPacket::Error { message }).await;
            return Ok(());
        }
    };

    let welcome = ServerPacket::Welcome {
        player_id: player_id.clone(),
        reconnect_token: token,
        snapshot,
    };
    if let Err(err) = send_direct(&mut ws, &welcome).await {
        cleanup_connection(&shared, &player_id, conn_id, &app);
        return Err(err);
    }

    broadcast_all(&shared, Some(&app));

    let (mut sender, mut receiver) = ws.split();
    loop {
        tokio::select! {
            maybe_packet = rx.recv() => {
                let Some(packet) = maybe_packet else {
                    let _ = sender.send(Message::Close(None)).await;
                    break;
                };
                let is_closed = matches!(packet, ServerPacket::Closed { .. });
                if let Some(msg) = text_msg(&packet) {
                    if sender.send(msg).await.is_err() {
                        break;
                    }
                }
                if is_closed {
                    let _ = sender.send(Message::Close(None)).await;
                    break;
                }
            }
            incoming = receiver.next() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        let parsed: Result<ClientPacket, _> = serde_json::from_str(text.as_str());
                        match parsed {
                            Ok(ClientPacket::Ping) => {
                                send_to_client(&shared, &player_id, conn_id, &tx, ServerPacket::Pong);
                            }
                            Ok(ClientPacket::Hello { .. }) => {
                                send_to_client(&shared, &player_id, conn_id, &tx, ServerPacket::Error {
                                    message: "Ты уже за столом.".into(),
                                });
                            }
                            Ok(ClientPacket::Action { action }) => {
                                handle_action(&shared, &app, &player_id, conn_id, &tx, action);
                            }
                            Err(_) => {
                                send_to_client(&shared, &player_id, conn_id, &tx, ServerPacket::Error {
                                    message: "Не понял команду. Попробуй ещё раз.".into(),
                                });
                            }
                        }
                    }
                    Some(Ok(Message::Binary(_))) => {}
                    Some(Ok(Message::Ping(payload))) => {
                        let _ = sender.send(Message::Pong(payload)).await;
                    }
                    Some(Ok(Message::Pong(_))) => {}
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                    _ => {}
                }
            }
        }
    }

    cleanup_connection(&shared, &player_id, conn_id, &app);
    Ok(())
}

fn register_hello(
    shared: &Arc<Mutex<LanShared>>,
    name: &str,
    reconnect_token: Option<&str>,
    tx: UnboundedSender<ServerPacket>,
    conn_id: Uuid,
) -> Result<(String, String, GameSnapshot), String> {
    let mut sh = shared.lock().map_err(|_| "Стол временно недоступен".to_string())?;

    // Reconnect path: keep the same seat, hand and token.
    if let Some(token) = reconnect_token {
        if let Some(pid) = sh.tokens.get(token).cloned() {
            if sh.session.engine.contains_player(&pid) {
                sh.session.set_connected(&pid, true);
                let pname = sh
                    .session
                    .engine
                    .player_name(&pid)
                    .unwrap_or_else(|| "Игрок".to_string());
                sh.session
                    .push_system_event(FeedKind::Info, format!("{pname} снова в сети."));
                sh.clients.insert(
                    pid.clone(),
                    ClientConn {
                        tx,
                        conn_id,
                        token: token.to_string(),
                    },
                );
                let snap = sh.session.snapshot_for(&pid);
                return Ok((pid, token.to_string(), snap));
            }
        }
    }

    if sh.session.phase() != "lobby" {
        return Err("Партия уже идёт. Попроси хозяина стола начать реванш или подожди новую.".into());
    }

    let clean_name: String = name.trim().chars().take(20).collect();
    let clean_name = if clean_name.is_empty() {
        "Гость".to_string()
    } else {
        clean_name
    };
    let pid = format!("p-{}", &Uuid::new_v4().to_string()[..8]);
    let token = Uuid::new_v4().to_string();
    sh.session
        .engine
        .add_player(pid.clone(), clean_name.clone(), false)?;
    sh.tokens.insert(token.clone(), pid.clone());
    sh.session
        .push_system_event(FeedKind::Info, format!("{clean_name} зашёл за стол."));
    sh.clients.insert(
        pid.clone(),
        ClientConn {
            tx,
            conn_id,
            token: token.clone(),
        },
    );
    let snap = sh.session.snapshot_for(&pid);
    Ok((pid, token, snap))
}

fn send_to_client(
    shared: &Arc<Mutex<LanShared>>,
    player_id: &str,
    conn_id: Uuid,
    tx: &UnboundedSender<ServerPacket>,
    packet: ServerPacket,
) {
    let active = shared
        .lock()
        .ok()
        .and_then(|sh| sh.clients.get(player_id).map(|c| c.conn_id == conn_id))
        .unwrap_or(false);
    if active {
        let _ = tx.send(packet);
    }
}

fn handle_action(
    shared: &Arc<Mutex<LanShared>>,
    app: &AppHandle,
    player_id: &str,
    conn_id: Uuid,
    tx: &UnboundedSender<ServerPacket>,
    action: ClientCommand,
) {
    let outcome: Result<(), String> = {
        let mut sh = match shared.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        let active = sh
            .clients
            .get(player_id)
            .map(|c| c.conn_id == conn_id)
            .unwrap_or(false);
        if !active {
            Err("Соединение устарело — переподключись к столу.".into())
        } else {
            sh.session.apply_as(player_id, action)
        }
    };
    match outcome {
        Ok(()) => broadcast_all(shared, Some(app)),
        Err(message) => {
            let _ = tx.send(ServerPacket::Error { message });
        }
    }
}

fn cleanup_connection(
    shared: &Arc<Mutex<LanShared>>,
    player_id: &str,
    conn_id: Uuid,
    app: &AppHandle,
) {
    let changed = {
        let Ok(mut sh) = shared.lock() else {
            return;
        };
        let is_current = sh
            .clients
            .get(player_id)
            .map(|c| c.conn_id == conn_id)
            .unwrap_or(false);
        if !is_current {
            false
        } else {
            let pname = sh
                .session
                .engine
                .player_name(player_id)
                .unwrap_or_else(|| "Гость".to_string());
            sh.clients.remove(player_id);
            if sh.session.phase() == "lobby" {
                sh.session.engine.remove_lobby_player(player_id);
                sh.tokens.retain(|_, v| v != player_id);
            } else {
                sh.session.set_connected(player_id, false);
                sh.session
                    .push_system_event(FeedKind::Info, format!("{pname} потерял связь."));
            }
            true
        }
    };
    if changed {
        broadcast_all(shared, Some(app));
    }
}

fn broadcast_all(shared: &Arc<Mutex<LanShared>>, app: Option<&AppHandle>) {
    let (messages, host_snapshot) = {
        let Ok(sh) = shared.lock() else {
            return;
        };
        let mut messages = Vec::with_capacity(sh.clients.len());
        for (pid, conn) in &sh.clients {
            messages.push((
                conn.tx.clone(),
                ServerPacket::Snapshot {
                    snapshot: sh.session.snapshot_for(pid),
                },
            ));
        }
        (messages, sh.session.snapshot())
    };
    for (tx, packet) in messages {
        let _ = tx.send(packet);
    }
    if let Some(app) = app {
        let _ = app.emit(SNAPSHOT_EVENT, host_snapshot);
    }
}

/// Called by Tauri commands after the host changes the session themselves.
pub fn broadcast_after_host_change(
    shared: &Arc<Mutex<LanShared>>,
    app: &AppHandle,
) -> GameSnapshot {
    broadcast_all(shared, Some(app));
    shared
        .lock()
        .ok()
        .map(|sh| sh.session.snapshot())
        .unwrap_or_else(|| panic!("LAN shared state poisoned"))
}

// Public wrapper used by lib.rs to send a "room closed" note and to access the
// host id without reaching into private fields.
pub fn lan_host_id(host: &LanHost) -> String {
    host.info.host_id.clone()
}
