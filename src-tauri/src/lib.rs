pub mod dedup;
pub mod lcu;
pub mod live_api;
pub mod models;
pub mod opgg;
pub mod resolver;
pub mod simulator;
pub mod watcher;

use crate::lcu::{discover_lockfile, LcuClient};
use crate::live_api::LiveClientApi;
use crate::models::{AppSettings, AppSnapshot, ParsedPasteResult};
use crate::opgg::{build_multi_opgg_url, normalize_region, parse_pasted_igns};
use crate::watcher::{
    apply_simulation, poll_once, spawn_background_watcher, RuntimeState, SharedState,
    EVENT_STATE_UPDATED,
};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;
use tokio::sync::Mutex;

#[tauri::command]
async fn get_state(state: State<'_, SharedState>) -> Result<AppSnapshot, String> {
    let guard = state.lock().await;
    Ok(guard.snapshot.clone())
}

#[tauri::command]
async fn update_settings(
    app: AppHandle,
    state: State<'_, SharedState>,
    settings: AppSettings,
) -> Result<AppSnapshot, String> {
    let updated_snap = {
        let mut guard = state.lock().await;
        guard.settings = settings.clone();
        guard.snapshot.settings = settings.clone();

        // Recompute active region and URLs immediately when region override changes
        let new_region = settings
            .region_override
            .as_deref()
            .map(normalize_region)
            .or_else(|| {
                guard
                    .snapshot
                    .connection
                    .detected_platform
                    .as_deref()
                    .and_then(crate::opgg::platform_to_opgg_region)
                    .map(ToString::to_string)
            })
            .unwrap_or_else(|| "na".to_string());

        guard.snapshot.connection.active_region = new_region.clone();
        for enemy in &mut guard.snapshot.enemies {
            if let Some(rid) = &enemy.riot_id {
                enemy.opgg_url = crate::opgg::build_profile_opgg_url(&new_region, rid);
            }
        }
        let ids: Vec<String> = guard
            .snapshot
            .enemies
            .iter()
            .filter_map(|e| e.riot_id.clone())
            .collect();
        guard.snapshot.multi_opgg_url = build_multi_opgg_url(&new_region, &ids);
        guard.snapshot.clone()
    };

    let _ = app.emit(EVENT_STATE_UPDATED, &updated_snap);
    Ok(updated_snap)
}

#[tauri::command]
async fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    if !url.starts_with("https://www.op.gg/") && !url.starts_with("https://op.gg/") {
        return Err("Only OP.GG URLs may be opened.".to_string());
    }
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|e| format!("Failed to open browser: {e}"))
}

#[tauri::command]
async fn open_multi_opgg(app: AppHandle, state: State<'_, SharedState>) -> Result<String, String> {
    let url = {
        let guard = state.lock().await;
        guard
            .snapshot
            .multi_opgg_url
            .clone()
            .ok_or_else(|| "No visible enemy Riot IDs detected yet.".to_string())?
    };

    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|e| format!("Failed to open browser: {e}"))?;
    Ok(url)
}

#[tauri::command]
async fn parse_and_build_paste(
    state: State<'_, SharedState>,
    raw: String,
    region: Option<String>,
) -> Result<ParsedPasteResult, String> {
    let active_region = match region.filter(|r| !r.trim().is_empty()) {
        Some(r) => normalize_region(&r),
        None => {
            let guard = state.lock().await;
            guard.snapshot.connection.active_region.clone()
        }
    };
    let riot_ids = parse_pasted_igns(&raw);
    let multi_opgg_url = build_multi_opgg_url(&active_region, &riot_ids);
    Ok(ParsedPasteResult {
        riot_ids,
        multi_opgg_url,
        region: active_region,
    })
}

#[tauri::command]
async fn set_simulation(
    app: AppHandle,
    state: State<'_, SharedState>,
    scenario: Option<String>,
) -> Result<AppSnapshot, String> {
    Ok(apply_simulation(&app, state.inner(), scenario).await)
}

#[tauri::command]
async fn refresh_now(app: AppHandle, state: State<'_, SharedState>) -> Result<AppSnapshot, String> {
    let (sim, lockfile_override) = {
        let guard = state.lock().await;
        (
            guard.simulator_scenario.clone(),
            guard.settings.lockfile_path_override.clone(),
        )
    };
    if sim.is_some() {
        let guard = state.lock().await;
        return Ok(guard.snapshot.clone());
    }

    let lcu_pair = discover_lockfile(lockfile_override.as_deref())
        .and_then(|(lf, src)| LcuClient::new(&lf).ok().map(|c| (c, src)));
    let live_api = LiveClientApi::new();
    let _ = poll_once(&app, state.inner(), lcu_pair.as_ref(), &live_api).await;

    let guard = state.lock().await;
    Ok(guard.snapshot.clone())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let shared_state: SharedState = Arc::new(Mutex::new(RuntimeState::default()));

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(shared_state)
        .setup(|app| {
            let state = app.state::<SharedState>().inner().clone();
            spawn_background_watcher(app.handle().clone(), state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            update_settings,
            open_url,
            open_multi_opgg,
            parse_and_build_paste,
            set_simulation,
            refresh_now,
        ])
        .run(tauri::generate_context!())
        .expect("error while running 5s Assistant");
}
