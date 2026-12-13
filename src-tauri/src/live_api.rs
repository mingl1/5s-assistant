use crate::models::EnemySlot;
use crate::resolver::extract_live_client_enemies;
use serde_json::Value;
use std::time::Duration;

const LIVE_CLIENT_BASE: &str = "https://127.0.0.1:2999/liveclientdata";

#[derive(Clone)]
pub struct LiveClientApi {
    http: reqwest::Client,
}

#[derive(Debug, Clone)]
pub struct LiveClientSnapshot {
    pub enemies: Vec<EnemySlot>,
    pub game_mode: Option<String>,
    pub session_key: String,
}

impl LiveClientApi {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .timeout(Duration::from_millis(1200))
            .build()
            .expect("live client reqwest builder");
        Self { http }
    }

    /// Queries Riot's official local Live Client Data API (`127.0.0.1:2999`).
    /// Returns `None` whenever no match is actively loaded/running.
    pub async fn fetch_live_enemies(&self, region: &str) -> Option<LiveClientSnapshot> {
        let playerlist_resp = self
            .http
            .get(format!("{LIVE_CLIENT_BASE}/playerlist"))
            .send()
            .await
            .ok()?;

        if !playerlist_resp.status().is_success() {
            return None;
        }
        let playerlist: Value = playerlist_resp.json().await.ok()?;

        // Prefer `/activeplayer` because Riot keeps `riotId` accurate there even when Streamer Mode masks `/activeplayername`.
        let (active_riot_id, active_game_name) = match self
            .http
            .get(format!("{LIVE_CLIENT_BASE}/activeplayer"))
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(v) = resp.json::<Value>().await {
                    let rid = v.get("riotId").and_then(|x| x.as_str()).map(ToString::to_string);
                    let gn = v
                        .get("riotIdGameName")
                        .or_else(|| v.get("summonerName"))
                        .and_then(|x| x.as_str())
                        .map(ToString::to_string);
                    (rid, gn)
                } else {
                    (None, None)
                }
            }
            _ => (None, None),
        };

        let active_riot_id = match active_riot_id {
            Some(r) if !r.is_empty() => Some(r),
            _ => match self
                .http
                .get(format!("{LIVE_CLIENT_BASE}/activeplayername"))
                .send()
                .await
            {
                Ok(resp) if resp.status().is_success() => resp
                    .json::<String>()
                    .await
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty()),
                _ => None,
            },
        };

        let enemies = extract_live_client_enemies(
            &playerlist,
            active_riot_id.as_deref(),
            active_game_name.as_deref(),
            region,
        )?;

        let game_mode = self
            .http
            .get(format!("{LIVE_CLIENT_BASE}/gamestats"))
            .send()
            .await
            .ok()
            .filter(|r| r.status().is_success());

        let mode_str = if let Some(resp) = game_mode {
            resp.json::<Value>()
                .await
                .ok()
                .and_then(|v| v.get("gameMode").and_then(|x| x.as_str()).map(ToString::to_string))
        } else {
            None
        };

        // Build deterministic session key from sorted visible enemy Riot IDs + champions
        let mut sig: Vec<String> = enemies
            .iter()
            .map(|e| {
                e.riot_id
                    .clone()
                    .or_else(|| e.champion_name.clone())
                    .unwrap_or_else(|| format!("slot-{}", e.slot_index))
            })
            .collect();
        sig.sort();
        let session_key = format!("live2999:{}", sig.join(","));

        Some(LiveClientSnapshot {
            enemies,
            game_mode: mode_str,
            session_key,
        })
    }
}

impl Default for LiveClientApi {
    fn default() -> Self {
        Self::new()
    }
}
