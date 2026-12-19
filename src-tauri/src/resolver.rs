use crate::models::{EnemySlot, EnemySource, EnemyVisibility};
use crate::opgg::{build_profile_opgg_url, normalize_region};
use serde_json::Value;

pub const QUEUE_CUSTOM: u32 = 0;
pub const QUEUE_NORMAL_DRAFT: u32 = 400;
pub const QUEUE_RANKED_SOLO: u32 = 420;
pub const QUEUE_RANKED_FLEX: u32 = 440;
pub const QUEUE_ARAM: u32 = 450;
pub const QUEUE_CLASH: u32 = 700;
pub const QUEUE_RANKED_5S: u32 = 710;
pub const QUEUE_ARAM_CLASH: u32 = 720;

pub fn queue_label(queue_id: Option<u32>) -> String {
    match queue_id {
        Some(QUEUE_RANKED_5S) => "Ranked 5s".to_string(),
        Some(QUEUE_CLASH) => "Clash".to_string(),
        Some(QUEUE_ARAM_CLASH) => "ARAM Clash".to_string(),
        Some(QUEUE_RANKED_FLEX) => "Ranked Flex".to_string(),
        Some(QUEUE_RANKED_SOLO) => "Ranked Solo/Duo".to_string(),
        Some(QUEUE_NORMAL_DRAFT) => "Normal Draft".to_string(),
        Some(QUEUE_ARAM) => "ARAM".to_string(),
        Some(QUEUE_CUSTOM) => "Custom 5v5".to_string(),
        Some(id) => format!("Queue #{id}"),
        None => "Not in queue".to_string(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingEnemy {
    pub slot_index: usize,
    pub puuid: Option<String>,
    pub summoner_id: Option<i64>,
    pub direct_riot_id: Option<String>,
    pub position: Option<String>,
    pub champion_name: Option<String>,
    pub hidden: bool,
    pub source: EnemySource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedRoster {
    pub session_key: String,
    pub source: EnemySource,
    pub members: Vec<PendingEnemy>,
    /// LCU match id when known. `0` means Champ Select has not published a real id yet.
    pub game_id: i64,
}

pub fn format_riot_id_from_value(obj: &Value) -> Option<String> {
    let game_name = obj
        .get("gameName")
        .or_else(|| obj.get("riotIdGameName"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let tag_line = obj
        .get("tagLine")
        .or_else(|| obj.get("riotIdTagLine"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    if let (Some(g), Some(t)) = (game_name, tag_line) {
        return Some(format!("{g}#{t}"));
    }

    if let Some(riot_id) = obj
        .get("riotId")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| s.contains('#'))
    {
        if let Some((g, t)) = riot_id.split_once('#') {
            if !g.trim().is_empty() && !t.trim().is_empty() {
                return Some(format!("{}#{}", g.trim(), t.trim()));
            }
        }
    }

    None
}

fn normalize_position(raw: Option<&str>) -> Option<String> {
    let p = raw?.trim().to_ascii_uppercase();
    match p.as_str() {
        "TOP" => Some("TOP".to_string()),
        "JUNGLE" => Some("JGL".to_string()),
        "MIDDLE" | "MID" => Some("MID".to_string()),
        "BOTTOM" | "BOT" => Some("BOT".to_string()),
        "UTILITY" | "SUPPORT" => Some("SUP".to_string()),
        _ => None,
    }
}

/// Extracts enemy entries from LCU `GET /lol-champ-select/v1/session`.
///
/// Strictly respects Riot's `nameVisibilityType`: any enemy marked `"HIDDEN"`
/// (or lacking non-obfuscated identifiers) is marked `hidden: true` and skipped.
pub fn extract_champ_select_enemies(
    session: &Value,
    queue_id: Option<u32>,
) -> Option<ExtractedRoster> {
    let their_team = session.get("theirTeam")?.as_array()?;
    let game_id = session
        .get("gameId")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);

    let source = match queue_id {
        Some(QUEUE_CLASH) | Some(QUEUE_ARAM_CLASH) => EnemySource::ClashScouting,
        Some(QUEUE_CUSTOM) => EnemySource::CustomLobby,
        _ => EnemySource::Ranked5sChampSelect,
    };

    let mut members = Vec::with_capacity(their_team.len());
    for (idx, player) in their_team.iter().enumerate() {
        let visibility_type = player
            .get("nameVisibilityType")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        let position = normalize_position(
            player.get("assignedPosition").and_then(|v| v.as_str()),
        );

        if visibility_type.eq_ignore_ascii_case("HIDDEN") {
            members.push(PendingEnemy {
                slot_index: idx,
                puuid: None,
                summoner_id: None,
                direct_riot_id: None,
                position,
                champion_name: None,
                hidden: true,
                source,
            });
            continue;
        }

        let puuid = player
            .get("puuid")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);

        let summoner_id = player
            .get("summonerId")
            .and_then(|v| v.as_i64())
            .filter(|&id| id > 0);

        let direct_riot_id = format_riot_id_from_value(player);
        let is_hidden = puuid.is_none() && summoner_id.is_none() && direct_riot_id.is_none();

        members.push(PendingEnemy {
            slot_index: idx,
            puuid,
            summoner_id,
            direct_riot_id,
            position,
            champion_name: None,
            hidden: is_hidden,
            source,
        });
    }

    let q_part = queue_id.unwrap_or(0);
    let session_key = format!("champselect:{q_part}:{game_id}");
    Some(ExtractedRoster {
        session_key,
        source,
        members,
        game_id,
    })
}

/// Extracts opposing human players from LCU `GET /lol-lobby/v2/lobby` for Custom 5v5 games.
pub fn extract_custom_lobby_enemies(
    lobby: &Value,
    local_puuid: Option<&str>,
    local_summoner_id: Option<i64>,
) -> Option<ExtractedRoster> {
    let config = lobby.get("gameConfig")?;
    if !config.get("isCustom").and_then(|v| v.as_bool()).unwrap_or(false) {
        return None;
    }

    let team100 = config.get("customTeam100").and_then(|v| v.as_array())?;
    let team200 = config.get("customTeam200").and_then(|v| v.as_array())?;

    let matches_local = |p: &Value| -> bool {
        if let Some(lp) = local_puuid {
            if p.get("puuid").and_then(|v| v.as_str()) == Some(lp) {
                return true;
            }
        }
        if let Some(lsid) = local_summoner_id {
            if p.get("summonerId").and_then(|v| v.as_i64()) == Some(lsid) {
                return true;
            }
        }
        false
    };

    let enemy_team = if team100.iter().any(matches_local) {
        team200
    } else if team200.iter().any(matches_local) {
        team100
    } else {
        // Local player might be spectating; default to Team 200 if non-empty
        if !team200.is_empty() {
            team200
        } else {
            return None;
        }
    };

    let mut members = Vec::new();
    for player in enemy_team {
        // Skip bots
        if player.get("isBot").and_then(|v| v.as_bool()).unwrap_or(false) {
            continue;
        }
        if player
            .get("botId")
            .and_then(|v| v.as_str())
            .map(|s| !s.is_empty())
            .unwrap_or(false)
        {
            continue;
        }

        let puuid = player
            .get("puuid")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);
        let summoner_id = player
            .get("summonerId")
            .and_then(|v| v.as_i64())
            .filter(|&id| id > 0);
        let direct_riot_id = format_riot_id_from_value(player);

        if puuid.is_none() && summoner_id.is_none() && direct_riot_id.is_none() {
            continue;
        }

        let idx = members.len();
        members.push(PendingEnemy {
            slot_index: idx,
            puuid,
            summoner_id,
            direct_riot_id,
            position: None,
            champion_name: None,
            hidden: false,
            source: EnemySource::CustomLobby,
        });
    }

    if members.is_empty() {
        return None;
    }

    let party_id = lobby
        .get("partyId")
        .or_else(|| lobby.get("chatRoomId"))
        .and_then(|v| v.as_str())
        .unwrap_or("custom");

    let mut identity_parts: Vec<String> = members
        .iter()
        .filter_map(|m| {
            m.puuid
                .clone()
                .or_else(|| m.summoner_id.map(|id| id.to_string()))
                .or_else(|| m.direct_riot_id.clone())
        })
        .collect();
    identity_parts.sort();

    let session_key = format!("custom:{party_id}:{}", identity_parts.join(","));
    Some(ExtractedRoster {
        session_key,
        source: EnemySource::CustomLobby,
        members,
        game_id: 0,
    })
}

/// Identifies the opposing Clash roster ID from LCU tournament summary + bracket JSON.
pub fn extract_clash_opponent_roster_id(
    tournament_summary: &Value,
    bracket: &Value,
) -> Option<(String, String)> {
    let first = tournament_summary.as_array()?.first()?;
    let my_roster_id = first.get("rosterId")?.as_i64()?;
    let bracket_id = first
        .get("bracketId")
        .and_then(|v| v.as_i64().map(|n| n.to_string()).or_else(|| v.as_str().map(ToString::to_string)))?;

    let matches = bracket.get("matches")?.as_array()?;
    for m in matches {
        let status = m.get("status").and_then(|v| v.as_str()).unwrap_or("");
        if !matches!(status, "UPCOMING" | "STARTED" | "IN_PROGRESS") {
            continue;
        }
        let r1 = m.get("rosterId1").and_then(|v| v.as_i64()).unwrap_or(0);
        let r2 = m.get("rosterId2").and_then(|v| v.as_i64()).unwrap_or(0);
        if r1 == my_roster_id && r2 > 0 {
            return Some((bracket_id, r2.to_string()));
        }
        if r2 == my_roster_id && r1 > 0 {
            return Some((bracket_id, r1.to_string()));
        }
    }

    None
}

/// Extracts enemy members from LCU `GET /lol-clash/v1/roster/{opponentRosterId}`.
pub fn extract_clash_roster_members(
    bracket_id: &str,
    opponent_roster_id: &str,
    roster: &Value,
) -> Option<ExtractedRoster> {
    let raw_members = roster.get("members")?.as_array()?;
    let mut members = Vec::with_capacity(raw_members.len());
    for (idx, m) in raw_members.iter().enumerate() {
        let puuid = m
            .get("puuid")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);
        let summoner_id = m
            .get("summonerId")
            .and_then(|v| v.as_i64())
            .filter(|&id| id > 0);
        let position = normalize_position(m.get("position").and_then(|v| v.as_str()));
        let direct_riot_id = format_riot_id_from_value(m);

        let is_hidden =
            puuid.is_none() && summoner_id.is_none() && direct_riot_id.is_none();

        members.push(PendingEnemy {
            slot_index: idx,
            puuid,
            summoner_id,
            direct_riot_id,
            position,
            champion_name: None,
            hidden: is_hidden,
            source: EnemySource::ClashScouting,
        });
    }

    if members.is_empty() {
        return None;
    }

    Some(ExtractedRoster {
        session_key: format!("clash:{bracket_id}:{opponent_roster_id}"),
        source: EnemySource::ClashScouting,
        members,
        game_id: 0,
    })
}

/// Extracts enemies from LCU `GET /lol-gameflow/v1/session` once `InProgress` / loading screen begins.
pub fn extract_gameflow_loading_enemies(
    session: &Value,
    local_puuid: Option<&str>,
    local_summoner_id: Option<i64>,
) -> Option<ExtractedRoster> {
    let game_data = session.get("gameData")?;
    let team_one = game_data.get("teamOne").and_then(|v| v.as_array())?;
    let team_two = game_data.get("teamTwo").and_then(|v| v.as_array())?;

    if team_one.is_empty() && team_two.is_empty() {
        return None;
    }

    let matches_local = |p: &Value| -> bool {
        if let Some(lp) = local_puuid {
            if p.get("puuid").and_then(|v| v.as_str()) == Some(lp) {
                return true;
            }
        }
        if let Some(lsid) = local_summoner_id {
            if p.get("summonerId").and_then(|v| v.as_i64()) == Some(lsid) {
                return true;
            }
        }
        false
    };

    let enemies = if team_one.iter().any(matches_local) {
        team_two
    } else if team_two.iter().any(matches_local) {
        team_one
    } else {
        return None;
    };

    let game_id = game_data
        .get("gameId")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);

    let mut members = Vec::with_capacity(enemies.len());
    for (idx, p) in enemies.iter().enumerate() {
        let puuid = p
            .get("puuid")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);
        let summoner_id = p
            .get("summonerId")
            .and_then(|v| v.as_i64())
            .filter(|&id| id > 0);
        let direct_riot_id = format_riot_id_from_value(p);
        let position = normalize_position(p.get("selectedPosition").and_then(|v| v.as_str()));

        // Respect Streamer Mode / anonymous loading entries
        let is_hidden = puuid.is_none() && summoner_id.is_none() && direct_riot_id.is_none();

        members.push(PendingEnemy {
            slot_index: idx,
            puuid,
            summoner_id,
            direct_riot_id,
            position,
            champion_name: None,
            hidden: is_hidden,
            source: EnemySource::GameflowLoading,
        });
    }

    if members.is_empty() {
        return None;
    }

    Some(ExtractedRoster {
        session_key: format!("game:{game_id}"),
        source: EnemySource::GameflowLoading,
        members,
        game_id,
    })
}

/// Extracts enemies directly from Riot's official Live Client Data API
/// `GET https://127.0.0.1:2999/liveclientdata/playerlist`.
pub fn extract_live_client_enemies(
    playerlist: &Value,
    active_riot_id: Option<&str>,
    active_game_name: Option<&str>,
    region: &str,
) -> Option<Vec<EnemySlot>> {
    let players = playerlist.as_array()?;
    if players.is_empty() {
        return None;
    }

    let normalized_region = normalize_region(region);

    // Find active player's team ("ORDER" or "CHAOS")
    let my_team = players.iter().find_map(|p| {
        let p_riot = p.get("riotId").and_then(|v| v.as_str()).map(str::trim);
        let p_game = p
            .get("riotIdGameName")
            .and_then(|v| v.as_str())
            .map(str::trim);
        let p_summ = p.get("summonerName").and_then(|v| v.as_str()).map(str::trim);

        let matched = active_riot_id.is_some_and(|a| {
            let a = a.trim();
            !a.is_empty() && (p_riot == Some(a) || p_summ == Some(a))
        }) || active_game_name.is_some_and(|a| {
            let a = a.trim();
            !a.is_empty() && (p_game == Some(a) || p_summ == Some(a))
        });

        if matched {
            p.get("team").and_then(|v| v.as_str()).map(ToString::to_string)
        } else {
            None
        }
    })?;

    let mut slots = Vec::new();
    for p in players {
        if p.get("isBot").and_then(|v| v.as_bool()).unwrap_or(false) {
            continue;
        }
        let team = p.get("team").and_then(|v| v.as_str()).unwrap_or("");
        if team.is_empty() || team.eq_ignore_ascii_case(&my_team) {
            continue;
        }

        let champion_name = p
            .get("championName")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);

        let position = normalize_position(p.get("position").and_then(|v| v.as_str()));
        let candidate_riot_id = format_riot_id_from_value(p);

        // Streamer Mode detection: if Riot replaced player name with champion name or omitted tagline
        let is_streamer_hidden = match &candidate_riot_id {
            None => true,
            Some(rid) => champion_name
                .as_deref()
                .is_some_and(|champ| rid.eq_ignore_ascii_case(champ)),
        };

        let slot_index = slots.len();
        if is_streamer_hidden {
            slots.push(EnemySlot {
                slot_index,
                riot_id: None,
                display_label: "Hidden (Streamer Mode)".to_string(),
                position,
                champion_name,
                visibility: EnemyVisibility::Hidden,
                source: EnemySource::LiveClientApi,
                opgg_url: None,
            });
        } else if let Some(rid) = candidate_riot_id {
            let opgg_url = build_profile_opgg_url(&normalized_region, &rid);
            slots.push(EnemySlot {
                slot_index,
                riot_id: Some(rid.clone()),
                display_label: rid,
                position,
                champion_name,
                visibility: EnemyVisibility::Visible,
                source: EnemySource::LiveClientApi,
                opgg_url,
            });
        }
    }

    if slots.is_empty() {
        None
    } else {
        Some(slots)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extracts_ranked5s_champ_select_and_filters_streamer_mode() {
        let session = json!({
            "gameId": 555001,
            "theirTeam": [
                {
                    "cellId": 5,
                    "assignedPosition": "top",
                    "nameVisibilityType": "VISIBLE",
                    "puuid": "puuid-top",
                    "summonerId": 1001
                },
                {
                    "cellId": 6,
                    "assignedPosition": "jungle",
                    "nameVisibilityType": "HIDDEN",
                    "puuid": "",
                    "obfuscatedPuuid": "obf-jgl",
                    "summonerId": 0
                },
                {
                    "cellId": 7,
                    "assignedPosition": "middle",
                    "nameVisibilityType": "VISIBLE",
                    "puuid": "puuid-mid",
                    "summonerId": 1003
                }
            ]
        });

        let extracted = extract_champ_select_enemies(&session, Some(QUEUE_RANKED_5S)).unwrap();
        assert_eq!(extracted.session_key, "champselect:710:555001");
        assert_eq!(extracted.game_id, 555001);

        let mut pending = session.clone();
        pending["gameId"] = json!(0);
        let pending_extracted =
            extract_champ_select_enemies(&pending, Some(QUEUE_RANKED_5S)).unwrap();
        assert_eq!(pending_extracted.game_id, 0);
        assert_eq!(pending_extracted.session_key, "champselect:710:0");
        assert_eq!(extracted.source, EnemySource::Ranked5sChampSelect);
        assert_eq!(extracted.members.len(), 3);

        assert!(!extracted.members[0].hidden);
        assert_eq!(extracted.members[0].puuid.as_deref(), Some("puuid-top"));
        assert_eq!(extracted.members[0].position.as_deref(), Some("TOP"));

        // Hidden enemy MUST be skipped and never read obfuscatedPuuid
        assert!(extracted.members[1].hidden);
        assert_eq!(extracted.members[1].puuid, None);
        assert_eq!(extracted.members[1].summoner_id, None);

        assert!(!extracted.members[2].hidden);
        assert_eq!(extracted.members[2].position.as_deref(), Some("MID"));
    }

    #[test]
    fn extracts_custom_lobby_opposing_team_excluding_bots() {
        let lobby = json!({
            "partyId": "custom-room-1",
            "gameConfig": {
                "isCustom": true,
                "customTeam100": [
                    { "puuid": "me-puuid", "summonerId": 10 }
                ],
                "customTeam200": [
                    { "puuid": "enemy-1", "summonerId": 21, "gameName": "Alpha", "tagLine": "NA1" },
                    { "puuid": "enemy-2", "summonerId": 22 },
                    { "isBot": true, "botId": "bot_annie", "summonerId": 0 }
                ]
            }
        });

        let extracted = extract_custom_lobby_enemies(&lobby, Some("me-puuid"), Some(10)).unwrap();
        assert_eq!(extracted.source, EnemySource::CustomLobby);
        assert_eq!(extracted.members.len(), 2);
        assert_eq!(extracted.members[0].direct_riot_id.as_deref(), Some("Alpha#NA1"));
        assert_eq!(extracted.members[1].puuid.as_deref(), Some("enemy-2"));
    }

    #[test]
    fn extracts_clash_opponent_and_roster() {
        let summary = json!([{ "rosterId": 42, "bracketId": 9001 }]);
        let bracket = json!({
            "matches": [
                { "status": "COMPLETED", "rosterId1": 42, "rosterId2": 99 },
                { "status": "UPCOMING", "rosterId1": 77, "rosterId2": 42 }
            ]
        });

        let (bracket_id, opponent_id) =
            extract_clash_opponent_roster_id(&summary, &bracket).unwrap();
        assert_eq!(bracket_id, "9001");
        assert_eq!(opponent_id, "77");

        let roster = json!({
            "members": [
                { "summonerId": 501, "position": "TOP" },
                { "summonerId": 502, "position": "JUNGLE" }
            ]
        });
        let extracted = extract_clash_roster_members(&bracket_id, &opponent_id, &roster).unwrap();
        assert_eq!(extracted.session_key, "clash:9001:77");
        assert_eq!(extracted.members.len(), 2);
        assert_eq!(extracted.members[0].summoner_id, Some(501));
    }

    #[test]
    fn extracts_gameflow_loading_screen_enemies() {
        let session = json!({
            "gameData": {
                "gameId": 888999,
                "queue": { "id": 440 },
                "teamOne": [
                    { "puuid": "ally-1", "summonerId": 1 },
                    { "puuid": "me-puuid", "summonerId": 2 }
                ],
                "teamTwo": [
                    { "puuid": "e-1", "summonerId": 11, "selectedPosition": "TOP" },
                    { "puuid": "", "summonerId": 0, "selectedPosition": "JUNGLE" }
                ]
            }
        });

        let extracted =
            extract_gameflow_loading_enemies(&session, Some("me-puuid"), Some(2)).unwrap();
        assert_eq!(extracted.session_key, "game:888999");
        assert_eq!(extracted.game_id, 888999);
        assert_eq!(extracted.members.len(), 2);
        assert!(!extracted.members[0].hidden);
        assert!(extracted.members[1].hidden);
    }

    #[test]
    fn extracts_live_client_playerlist_and_respects_streamer_mode() {
        let playerlist = json!([
            {
                "championName": "Ahri",
                "isBot": false,
                "position": "MIDDLE",
                "riotId": "MePlayer#NA1",
                "riotIdGameName": "MePlayer",
                "riotIdTagLine": "NA1",
                "team": "ORDER"
            },
            {
                "championName": "Zed",
                "isBot": false,
                "position": "MIDDLE",
                "riotId": "EnemyMid#NA1",
                "riotIdGameName": "EnemyMid",
                "riotIdTagLine": "NA1",
                "team": "CHAOS"
            },
            {
                "championName": "Lee Sin",
                "isBot": false,
                "position": "JUNGLE",
                "riotId": "",
                "riotIdGameName": "",
                "riotIdTagLine": "",
                "summonerName": "Lee Sin",
                "team": "CHAOS"
            },
            {
                "championName": "Annie",
                "isBot": true,
                "position": "TOP",
                "riotId": "Annie Bot#BOT",
                "team": "CHAOS"
            }
        ]);

        let enemies =
            extract_live_client_enemies(&playerlist, Some("MePlayer#NA1"), Some("MePlayer"), "na1")
                .unwrap();
        assert_eq!(enemies.len(), 2);
        assert_eq!(enemies[0].riot_id.as_deref(), Some("EnemyMid#NA1"));
        assert_eq!(enemies[0].visibility, EnemyVisibility::Visible);
        assert_eq!(
            enemies[0].opgg_url.as_deref(),
            Some("https://www.op.gg/summoners/na/EnemyMid-NA1")
        );

        assert_eq!(enemies[1].visibility, EnemyVisibility::Hidden);
        assert_eq!(enemies[1].riot_id, None);
        assert_eq!(enemies[1].champion_name.as_deref(), Some("Lee Sin"));
    }
}
