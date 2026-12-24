use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, State};

use crate::game_core::session::{LocalSession, SessionState};
use crate::net::lan::{
    broadcast_after_host_change, start_lan_host, stop_lan_host, LanHost, LanShared,
};
use crate::net::protocol::{
    ClientCommand, GameMode, GameSnapshot, LanInfo, RoomConfig,
};

pub mod game_core {
    pub mod bot_ai;
    pub mod deck;
    pub mod durak;
    pub mod poker;
    pub mod poker_ai;
    pub mod session;
}

pub mod net {
    pub mod lan;
    pub mod protocol;
}

#[derive(Default)]
pub struct LanState {
    pub host: Mutex<Option<LanHost>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LanStartResult {
    info: LanInfo,
    snapshot: GameSnapshot,
}

fn save_session(state: &State<'_, SessionState>, session: LocalSession) -> Result<GameSnapshot, String> {
    let snap = session.snapshot();
    let mut guard = state.session.lock().map_err(|_| "Сессия недоступна".to_string())?;
    *guard = Some(session);
    Ok(snap)
}

#[tauri::command]
fn padik_create_game(
    state: State<'_, SessionState>,
    mode: GameMode,
    player_name: String,
    config: RoomConfig,
) -> Result<GameSnapshot, String> {
    let session = LocalSession::create(mode, player_name, config);
    save_session(&state, session)
}

#[tauri::command]
fn padik_command(
    state: State<'_, SessionState>,
    command: ClientCommand,
) -> Result<GameSnapshot, String> {
    let mut guard = state.session.lock().map_err(|_| "Сессия недоступна".to_string())?;
    let session = guard.as_mut().ok_or("Стол ещё не собран")?;
    let host_id = session.host_player_id.clone();
    session.apply_as(&host_id, command)?;
    Ok(session.snapshot())
}

#[tauri::command]
fn padik_session(state: State<'_, SessionState>) -> Result<Option<GameSnapshot>, String> {
    let guard = state.session.lock().map_err(|_| "Сессия недоступна".to_string())?;
    Ok(guard.as_ref().map(|s| s.snapshot()))
}

#[tauri::command]
fn padik_leave(state: State<'_, SessionState>) -> Result<(), String> {
    let mut guard = state.session.lock().map_err(|_| "Сессия недоступна".to_string())?;
    *guard = None;
    Ok(())
}

#[tauri::command]
async fn lan_start_host(
    app: AppHandle,
    state: State<'_, LanState>,
    mode: GameMode,
    player_name: String,
    config: RoomConfig,
) -> Result<LanStartResult, String> {
    if let Some(old) = state
        .host
        .lock()
        .map_err(|_| "Сетевое состояние недоступно".to_string())?
        .take()
    {
        stop_lan_host(old);
    }

    let host = start_lan_host(app, mode, player_name, config).await?;
    let snapshot = host
        .shared
        .lock()
        .map_err(|_| "Стол временно недоступен".to_string())?
        .session
        .snapshot();
    let info = host.info.clone();
    *state
        .host
        .lock()
        .map_err(|_| "Сетевое состояние недоступно".to_string())? = Some(host);
    Ok(LanStartResult { info, snapshot })
}

#[tauri::command]
fn lan_command(
    app: AppHandle,
    state: State<'_, LanState>,
    command: ClientCommand,
) -> Result<GameSnapshot, String> {
    let guard = state
        .host
        .lock()
        .map_err(|_| "Сетевое состояние недоступно".to_string())?;
    let host = guard.as_ref().ok_or("Сетевой стол не открыт")?;
    let shared: std::sync::Arc<Mutex<LanShared>> = host.shared.clone();
    let host_id = host.info.host_id.clone();
    {
        let mut sh = shared.lock().map_err(|_| "Стол временно недоступен".to_string())?;
        sh.session.apply_as(&host_id, command)?;
    }
    Ok(broadcast_after_host_change(&shared, &app))
}

#[tauri::command]
fn lan_stop_host(state: State<'_, LanState>) -> Result<(), String> {
    let host = state
        .host
        .lock()
        .map_err(|_| "Сетевое состояние недоступно".to_string())?
        .take();
    if let Some(host) = host {
        stop_lan_host(host);
    }
    Ok(())
}

#[tauri::command]
fn lan_host_snapshot(state: State<'_, LanState>) -> Result<Option<GameSnapshot>, String> {
    let guard = state
        .host
        .lock()
        .map_err(|_| "Сетевое состояние недоступно".to_string())?;
    let Some(host) = guard.as_ref() else {
        return Ok(None);
    };
    let shared = host.shared.clone();
    let snap = shared
        .lock()
        .map_err(|_| "Стол временно недоступен".to_string())?
        .session
        .snapshot();
    Ok(Some(snap))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(SessionState::default())
        .manage(LanState::default())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            padik_create_game,
            padik_command,
            padik_session,
            padik_leave,
            lan_start_host,
            lan_command,
            lan_stop_host,
            lan_host_snapshot,
        ])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
