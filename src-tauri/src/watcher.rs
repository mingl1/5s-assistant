use crate::dedup::SessionDeduplicator;
use crate::lcu::{discover_lockfile, LcuClient};
use crate::live_api::LiveClientApi;
use crate::models::{
    AppSettings, AppSnapshot, ConnectionState, EnemySlot, EnemySource, EnemyVisibility,
};
use crate::opgg::{
    build_multi_opgg_url, build_profile_opgg_url, normalize_region, platform_to_opgg_region,
};
use crate::resolver::{
    extract_champ_select_enemies, extract_clash_opponent_roster_id, extract_clash_roster_members,
    extract_custom_lobby_enemies, extract_gameflow_loading_enemies, queue_label, ExtractedRoster,
    QUEUE_CLASH,
};
use crate::simulator::build_simulated_snapshot;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tauri_plugin_opener::OpenerExt;
use tokio::sync::{mpsc, Mutex};

pub const EVENT_STATE_UPDATED: &str = "app-state-updated";

pub struct RuntimeState {
    pub snapshot: AppSnapshot,
    pub settings: AppSettings,
    pub dedup: SessionDeduplicator,
    pub simulator_scenario: Option<String>,
    pub identity_cache: HashMap<String, String>,
}

impl Default for RuntimeState {
    fn default() -> Self {
        Self {
            snapshot: AppSnapshot::default(),
            settings: AppSettings::default(),
            dedup: SessionDeduplicator::new(),
            simulator_scenario: None,
            identity_cache: HashMap::new(),
        }
    }
}

pub type SharedState = Arc<Mutex<RuntimeState>>;

pub fn spawn_background_watcher(app: AppHandle, state: SharedState) {
    tauri::async_runtime::spawn(async move {
        let live_api = LiveClientApi::new();
        let mut active_lcu: Option<(LcuClient, String)> = None;
        let mut ws_task: Option<tauri::async_runtime::JoinHandle<()>> = None;
        let (ws_tx, mut ws_rx) = mpsc::channel::<String>(32);

        loop {
            let (sim_scenario, lockfile_override) = {
                let guard = state.lock().await;
                (
                    guard.simulator_scenario.clone(),
                    guard.settings.lockfile_path_override.clone(),
                )
            };

            if sim_scenario.is_some() {
                tokio::time::sleep(Duration::from_millis(500)).await;
                continue;
            }

            // Ensure LCU connection if available
            if active_lcu.is_none() {
                if let Some((lockfile, source)) = discover_lockfile(lockfile_override.as_deref()) {
                    if let Ok(client) = LcuClient::new(&lockfile) {
                        if let Some(handle) = ws_task.take() {
                            handle.abort();
                        }
                        let ws_client = client.clone();
                        let tx_clone = ws_tx.clone();
                        ws_task = Some(tauri::async_runtime::spawn(async move {
                            let _ = ws_client.run_websocket_listener(tx_clone).await;
                        }));
                        active_lcu = Some((client, source));
                    }
                }
            }

            // Perform one full poll cycle
            let lcu_alive = poll_once(&app, &state, active_lcu.as_ref(), &live_api).await;
            if !lcu_alive && active_lcu.is_some() {
                active_lcu = None;
                if let Some(handle) = ws_task.take() {
                    handle.abort();
                }
            }

            // Wait either for an LCU WebSocket event or 2s timer tick
            tokio::select! {
                _ = ws_rx.recv() => {
                    // Drain burst of back-to-back WS frames before polling
                    while ws_rx.try_recv().is_ok() {}
                    tokio::time::sleep(Duration::from_millis(120)).await;
                }
                _ = tokio::time::sleep(Duration::from_secs(2)) => {}
            }
        }
    });
}

/// Runs a single refresh pass (also callable on-demand via `refresh_now`).
/// Returns `true` if the LCU client is still reachable.
pub async fn poll_once(
    app: &AppHandle,
    state: &SharedState,
    active_lcu: Option<&(LcuClient, String)>,
    live_api: &LiveClientApi,
) -> bool {
    let settings = { state.lock().await.settings.clone() };

    let mut lcu_alive = false;
    let mut detected_platform: Option<String> = None;
    let mut lcu_port: Option<u16> = None;
    let mut lockfile_source: Option<String> = None;
    let mut phase = "Disconnected".to_string();
    let mut queue_id: Option<u32> = None;
    let mut extracted: Option<ExtractedRoster> = None;
    let mut status_message = "Waiting for League Client or active match...".to_string();

    if let Some((lcu, source)) = active_lcu {
        match lcu.get_gameflow_phase().await {
            Ok(p) => {
                lcu_alive = true;
                lcu_port = Some(lcu.port());
                lockfile_source = Some(source.clone());
                phase = p;
                detected_platform = lcu.get_region_platform().await;

                let (local_puuid, local_sid) = lcu
                    .get_current_summoner()
                    .await
                    .unwrap_or((None, None));

                if let Some(gf_session) = lcu.get_gameflow_session().await {
                    queue_id = gf_session
                        .pointer("/gameData/queue/id")
                        .and_then(|v| v.as_u64())
                        .map(|n| n as u32);

                    if matches!(phase.as_str(), "InProgress" | "GameStart" | "Reconnect") {
                        extracted = extract_gameflow_loading_enemies(
                            &gf_session,
                            local_puuid.as_deref(),
                            local_sid,
                        );
                    }
                }

                // Champ Select (Ranked 5s 710, Custom, Clash, Flex, etc.)
                if phase == "ChampSelect" {
                    if let Some(cs_session) = lcu.get_champ_select_session().await {
                        extracted = extract_champ_select_enemies(&cs_session, queue_id);
                    }
                }

                // Custom 5v5 Lobby pre-draft
                if extracted.is_none() && phase == "Lobby" {
                    if let Some(lobby) = lcu.get_lobby().await {
                        if queue_id.is_none() {
                            queue_id = lobby
                                .pointer("/gameConfig/queueId")
                                .and_then(|v| v.as_u64())
                                .map(|n| n as u32);
                        }
                        extracted = extract_custom_lobby_enemies(
                            &lobby,
                            local_puuid.as_deref(),
                            local_sid,
                        );
                    }
                }

                // Clash scouting pre-draft
                if extracted.is_none()
                    && (queue_id == Some(QUEUE_CLASH)
                        || matches!(phase.as_str(), "Lobby" | "ReadyCheck" | "Matchmaking" | "None"))
                {
                    if let Some(summary) = lcu.get_clash_tournament_summary().await {
                        if let Some(bracket_id) = summary
                            .as_array()
                            .and_then(|a| a.first())
                            .and_then(|f| {
                                f.get("bracketId").and_then(|v| {
                                    v.as_i64()
                                        .map(|n| n.to_string())
                                        .or_else(|| v.as_str().map(ToString::to_string))
                                })
                            })
                        {
                            if let Some(bracket) = lcu.get_clash_bracket(&bracket_id).await {
                                if let Some((bid, opp_id)) =
                                    extract_clash_opponent_roster_id(&summary, &bracket)
                                {
                                    if let Some(roster) = lcu.get_clash_roster(&opp_id).await {
                                        extracted =
                                            extract_clash_roster_members(&bid, &opp_id, &roster);
                                        if extracted.is_some() {
                                            queue_id = Some(QUEUE_CLASH);
                                            phase = "ClashScouting".to_string();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Err(_) => {
                lcu_alive = false;
            }
        }
    }

    let active_region = settings
        .region_override
        .as_deref()
        .map(normalize_region)
        .or_else(|| {
            detected_platform
                .as_deref()
                .and_then(platform_to_opgg_region)
                .map(ToString::to_string)
        })
        .unwrap_or_else(|| "na".to_string());

    // Resolve LCU pending enemies into EnemySlot list
    let mut enemies: Vec<EnemySlot> = Vec::new();
    let mut session_key: Option<String> = None;
    let mut primary_source: Option<EnemySource> = None;

    if let (Some(roster), Some((lcu, _))) = (extracted, active_lcu.filter(|_| lcu_alive)) {
        session_key = Some(roster.session_key);
        primary_source = Some(roster.source);

        for pending in roster.members {
            if pending.hidden {
                enemies.push(EnemySlot {
                    slot_index: pending.slot_index,
                    riot_id: None,
                    display_label: "Hidden by Riot / Streamer Mode".to_string(),
                    position: pending.position,
                    champion_name: pending.champion_name,
                    visibility: EnemyVisibility::Hidden,
                    source: pending.source,
                    opgg_url: None,
                });
                continue;
            }

            let cache_key = pending
                .puuid
                .clone()
                .or_else(|| pending.summoner_id.map(|id| format!("sid:{id}")));

            let mut resolved = pending.direct_riot_id.clone();
            if resolved.is_none() {
                if let Some(ck) = &cache_key {
                    let guard = state.lock().await;
                    resolved = guard.identity_cache.get(ck).cloned();
                }
            }
            if resolved.is_none() {
                resolved = lcu
                    .resolve_summoner_riot_id(pending.puuid.as_deref(), pending.summoner_id)
                    .await;
                if let (Some(ck), Some(rid)) = (&cache_key, &resolved) {
                    let mut guard = state.lock().await;
                    guard.identity_cache.insert(ck.clone(), rid.clone());
                }
            }

            match resolved {
                Some(rid) => {
                    let opgg_url = build_profile_opgg_url(&active_region, &rid);
                    enemies.push(EnemySlot {
                        slot_index: pending.slot_index,
                        riot_id: Some(rid.clone()),
                        display_label: rid,
                        position: pending.position,
                        champion_name: pending.champion_name,
                        visibility: EnemyVisibility::Visible,
                        source: pending.source,
                        opgg_url,
                    });
                }
                None => {
                    enemies.push(EnemySlot {
                        slot_index: pending.slot_index,
                        riot_id: None,
                        display_label: "Resolving player...".to_string(),
                        position: pending.position,
                        champion_name: pending.champion_name,
                        visibility: EnemyVisibility::Unresolved,
                        source: pending.source,
                        opgg_url: None,
                    });
                }
            }
        }
    }

    // Check official Live Client Data API (:2999) whenever in-game or as fallback
    let mut live_connected = false;
    let should_poll_live =
        !lcu_alive || matches!(phase.as_str(), "InProgress" | "GameStart" | "Reconnect");

    if should_poll_live {
        if let Some(live_snap) = live_api.fetch_live_enemies(&active_region).await {
            live_connected = true;
            if !lcu_alive {
                phase = "InProgress".to_string();
            }
            let lcu_visible = enemies.iter().filter(|e| e.riot_id.is_some()).count();
            let live_visible = live_snap
                .enemies
                .iter()
                .filter(|e| e.riot_id.is_some())
                .count();
            if enemies.is_empty() || live_visible > lcu_visible {
                enemies = live_snap.enemies;
                if session_key.is_none() {
                    session_key = Some(live_snap.session_key);
                }
                primary_source = Some(EnemySource::LiveClientApi);
            }
        }
    }

    let visible_ids: Vec<String> = enemies.iter().filter_map(|e| e.riot_id.clone()).collect();
    let hidden_count = enemies
        .iter()
        .filter(|e| e.visibility == EnemyVisibility::Hidden)
        .count();
    let multi_opgg_url = build_multi_opgg_url(&active_region, &visible_ids);

    if !visible_ids.is_empty() {
        status_message = if hidden_count > 0 {
            format!(
                "Resolved {} enemies ({} hidden by Riot/Streamer Mode).",
                visible_ids.len(),
                hidden_count
            )
        } else {
            format!("Resolved {} enemies — ready for Multi-OP.GG.", visible_ids.len())
        };
    } else if hidden_count > 0 {
        status_message =
            "Enemies are hidden in this queue's Champ Select — will auto-pull at loading screen."
                .to_string();
    } else if lcu_alive {
        status_message = format!("Connected to League Client ({phase}). Waiting for 5v5 lobby or draft...");
    }

    let mut auto_open_url: Option<(String, String)> = None;
    let new_snapshot = {
        let mut guard = state.lock().await;
        if guard.simulator_scenario.is_some() {
            return lcu_alive;
        }

        if let (Some(key), Some(url), Some(src)) = (&session_key, &multi_opgg_url, primary_source) {
            if guard
                .dedup
                .should_auto_open(key, visible_ids.len(), src, guard.settings.auto_open)
            {
                guard.dedup.mark_opened(key.clone());
                auto_open_url = Some((key.clone(), url.clone()));
            }
        }

        let auto_opened = session_key
            .as_deref()
            .is_some_and(|k| guard.dedup.has_opened(k));

        let last_msg = if auto_open_url.is_some() {
            Some("Auto-opened enemy Multi-OP.GG for this session.".to_string())
        } else {
            guard.snapshot.last_auto_open_message.clone()
        };

        let snap = AppSnapshot {
            connection: ConnectionState {
                lcu_connected: lcu_alive,
                lcu_port,
                live_client_connected: live_connected,
                detected_platform,
                active_region,
                lockfile_source,
            },
            queue_id,
            queue_label: queue_label(queue_id),
            gameflow_phase: phase,
            session_key,
            enemies,
            multi_opgg_url,
            auto_opened_for_session: auto_opened,
            last_auto_open_message: last_msg,
            simulator_scenario: None,
            settings: guard.settings.clone(),
            status_message,
        };

        let changed = guard.snapshot != snap;
        guard.snapshot = snap.clone();
        if changed {
            Some(snap)
        } else {
            None
        }
    };

    if let Some((_, url)) = auto_open_url {
        let _ = app.opener().open_url(&url, None::<&str>);
    }

    if let Some(snap) = new_snapshot {
        let _ = app.emit(EVENT_STATE_UPDATED, &snap);
    }

    lcu_alive
}

/// Applies a simulated scenario (or exits simulation when `None`) and optionally triggers
/// the same session-deduplicated auto-open behavior as a real match.
pub async fn apply_simulation(
    app: &AppHandle,
    state: &SharedState,
    scenario: Option<String>,
) -> AppSnapshot {
    let mut url_to_open: Option<String> = None;

    let snap = {
        let mut guard = state.lock().await;
        guard.simulator_scenario = scenario.clone();

        match scenario.as_deref() {
            Some(name) => {
                if let Some(mut sim) = build_simulated_snapshot(name, &guard.settings) {
                    let visible_count = sim.enemies.iter().filter(|e| e.riot_id.is_some()).count();
                    let src = sim
                        .enemies
                        .first()
                        .map(|e| e.source)
                        .unwrap_or(EnemySource::Simulator);
                    if let (Some(key), Some(url)) = (&sim.session_key, &sim.multi_opgg_url) {
                        if guard
                            .dedup
                            .should_auto_open(key, visible_count, src, guard.settings.auto_open)
                        {
                            guard.dedup.mark_opened(key.clone());
                            sim.auto_opened_for_session = true;
                            sim.last_auto_open_message =
                                Some("Auto-opened simulated Multi-OP.GG once for this scenario.".to_string());
                            url_to_open = Some(url.clone());
                        } else {
                            sim.auto_opened_for_session = guard.dedup.has_opened(key);
                        }
                    }
                    guard.snapshot = sim.clone();
                    sim
                } else {
                    guard.simulator_scenario = None;
                    guard.snapshot = AppSnapshot {
                        settings: guard.settings.clone(),
                        ..AppSnapshot::default()
                    };
                    guard.snapshot.clone()
                }
            }
            None => {
                guard.dedup.reset();
                guard.snapshot = AppSnapshot {
                    settings: guard.settings.clone(),
                    ..AppSnapshot::default()
                };
                guard.snapshot.clone()
            }
        }
    };

    if let Some(url) = url_to_open {
        let _ = app.opener().open_url(&url, None::<&str>);
    }

    let _ = app.emit(EVENT_STATE_UPDATED, &snap);
    snap
}
