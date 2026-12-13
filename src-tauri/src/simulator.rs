use crate::models::{
    AppSettings, AppSnapshot, ConnectionState, EnemySlot, EnemySource, EnemyVisibility,
};
use crate::opgg::{build_multi_opgg_url, build_profile_opgg_url, normalize_region};
use crate::resolver::{
    queue_label, QUEUE_CLASH, QUEUE_CUSTOM, QUEUE_RANKED_5S, QUEUE_RANKED_FLEX,
};

fn slot(
    idx: usize,
    riot_id: Option<&str>,
    position: Option<&str>,
    champion: Option<&str>,
    source: EnemySource,
    region: &str,
) -> EnemySlot {
    match riot_id {
        Some(rid) => EnemySlot {
            slot_index: idx,
            riot_id: Some(rid.to_string()),
            display_label: rid.to_string(),
            position: position.map(ToString::to_string),
            champion_name: champion.map(ToString::to_string),
            visibility: EnemyVisibility::Visible,
            source,
            opgg_url: build_profile_opgg_url(region, rid),
        },
        None => EnemySlot {
            slot_index: idx,
            riot_id: None,
            display_label: "Hidden by Riot / Streamer Mode".to_string(),
            position: position.map(ToString::to_string),
            champion_name: champion.map(ToString::to_string),
            visibility: EnemyVisibility::Hidden,
            source,
            opgg_url: None,
        },
    }
}

pub fn build_simulated_snapshot(scenario: &str, settings: &AppSettings) -> Option<AppSnapshot> {
    let region = settings
        .region_override
        .as_deref()
        .map(normalize_region)
        .unwrap_or_else(|| "na".to_string());

    let (queue_id, phase, lcu, live, session_key, enemies, status_msg) = match scenario {
        "ranked5s_champ_select" => {
            let src = EnemySource::Ranked5sChampSelect;
            let list = vec![
                slot(0, Some("SolarBacca#NA1"), Some("TOP"), None, src, &region),
                slot(1, Some("Blaber#NA1"), Some("JGL"), None, src, &region),
                slot(2, Some("APA#NA1"), Some("MID"), None, src, &region),
                slot(3, Some("Yeon#NA1"), Some("BOT"), None, src, &region),
                slot(4, Some("CoreJJ#NA1"), Some("SUP"), None, src, &region),
            ];
            (
                Some(QUEUE_RANKED_5S),
                "ChampSelect",
                true,
                false,
                "sim:champselect:710:1",
                list,
                "Ranked 5s Champ Select detected — 5 enemies resolved via LCU.",
            )
        }
        "custom_lobby" => {
            let src = EnemySource::CustomLobby;
            let list = vec![
                slot(0, Some("Impact#NA1"), None, None, src, &region),
                slot(1, Some("River#NA1"), None, None, src, &region),
                slot(2, Some("Quid#NA1"), None, None, src, &region),
                slot(3, Some("Massu#NA1"), None, None, src, &region),
                slot(4, Some("Busio#NA1"), None, None, src, &region),
            ];
            (
                Some(QUEUE_CUSTOM),
                "Lobby",
                true,
                false,
                "sim:custom:scrim-1",
                list,
                "Custom 5v5 lobby detected — enemy Team 200 resolved pre-draft.",
            )
        }
        "clash_scouting" => {
            let src = EnemySource::ClashScouting;
            let list = vec![
                slot(0, Some("Bwipo#NA1"), Some("TOP"), None, src, &region),
                slot(1, Some("Inspired#NA1"), Some("JGL"), None, src, &region),
                slot(2, Some("Quad#NA1"), Some("MID"), None, src, &region),
                slot(3, Some("Berserker#NA1"), Some("BOT"), None, src, &region),
                slot(4, Some("Vulcan#NA1"), Some("SUP"), None, src, &region),
            ];
            (
                Some(QUEUE_CLASH),
                "ClashScouting",
                true,
                false,
                "sim:clash:9001:77",
                list,
                "Clash scouting phase — opposing bracket roster resolved pre-draft.",
            )
        }
        "flex_loading" => {
            let src = EnemySource::LiveClientApi;
            let list = vec![
                slot(0, Some("Dhokla#NA1"), Some("TOP"), Some("Ornn"), src, &region),
                slot(1, Some("Contractz#NA1"), Some("JGL"), Some("Lee Sin"), src, &region),
                slot(2, Some("Palafox#NA1"), Some("MID"), Some("Orianna"), src, &region),
                slot(3, Some("FBI#NA1"), Some("BOT"), Some("Jinx"), src, &region),
                slot(4, Some("Huhi#NA1"), Some("SUP"), Some("Thresh"), src, &region),
            ];
            (
                Some(QUEUE_RANKED_FLEX),
                "InProgress",
                true,
                true,
                "sim:live2999:flex-1",
                list,
                "Ranked Flex in-game — 5 enemies resolved via Live Client Data API (:2999).",
            )
        }
        "streamer_mode" => {
            let src = EnemySource::Ranked5sChampSelect;
            let list = vec![
                slot(0, Some("Sniper#NA1"), Some("TOP"), None, src, &region),
                slot(1, None, Some("JGL"), None, src, &region),
                slot(2, Some("Jojo#NA1"), Some("MID"), None, src, &region),
                slot(3, None, Some("BOT"), None, src, &region),
                slot(4, Some("Eyla#NA1"), Some("SUP"), None, src, &region),
            ];
            (
                Some(QUEUE_RANKED_5S),
                "ChampSelect",
                true,
                false,
                "sim:champselect:710:streamer",
                list,
                "Ranked 5s Champ Select — 3 visible enemies resolved (2 hidden by Streamer Mode).",
            )
        }
        "flex_champ_select_hidden" => {
            let src = EnemySource::Ranked5sChampSelect;
            let list = (0..5)
                .map(|i| slot(i, None, None, None, src, &region))
                .collect();
            (
                Some(QUEUE_RANKED_FLEX),
                "ChampSelect",
                true,
                false,
                "sim:champselect:440:hidden",
                list,
                "Ranked Flex hides enemies during Champ Select — will auto-pull at loading screen.",
            )
        }
        _ => return None,
    };

    let visible_ids: Vec<String> = enemies.iter().filter_map(|e| e.riot_id.clone()).collect();
    let multi_opgg_url = build_multi_opgg_url(&region, &visible_ids);

    Some(AppSnapshot {
        connection: ConnectionState {
            lcu_connected: lcu,
            lcu_port: if lcu { Some(54321) } else { None },
            live_client_connected: live,
            detected_platform: Some("NA1".to_string()),
            active_region: region,
            lockfile_source: Some("simulator".to_string()),
        },
        queue_id,
        queue_label: queue_label(queue_id),
        gameflow_phase: phase.to_string(),
        session_key: Some(session_key.to_string()),
        enemies,
        multi_opgg_url,
        auto_opened_for_session: false,
        last_auto_open_message: None,
        simulator_scenario: Some(scenario.to_string()),
        settings: settings.clone(),
        status_message: status_msg.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulates_all_scenarios_with_valid_urls_and_visibility() {
        let settings = AppSettings::default();

        let r5 = build_simulated_snapshot("ranked5s_champ_select", &settings).unwrap();
        assert_eq!(r5.queue_id, Some(QUEUE_RANKED_5S));
        assert_eq!(r5.enemies.len(), 5);
        assert!(r5.multi_opgg_url.unwrap().starts_with("https://www.op.gg/multisearch/na?summoners="));

        let sm = build_simulated_snapshot("streamer_mode", &settings).unwrap();
        let visible = sm.enemies.iter().filter(|e| e.visibility == EnemyVisibility::Visible).count();
        let hidden = sm.enemies.iter().filter(|e| e.visibility == EnemyVisibility::Hidden).count();
        assert_eq!(visible, 3);
        assert_eq!(hidden, 2);
        assert!(sm.multi_opgg_url.is_some());

        let flex_hidden = build_simulated_snapshot("flex_champ_select_hidden", &settings).unwrap();
        assert_eq!(flex_hidden.multi_opgg_url, None);

        let flex_live = build_simulated_snapshot("flex_loading", &settings).unwrap();
        assert!(flex_live.connection.live_client_connected);
        assert!(flex_live.multi_opgg_url.is_some());

        let euw_settings = AppSettings {
            region_override: Some("euw".to_string()),
            ..AppSettings::default()
        };
        let clash = build_simulated_snapshot("clash_scouting", &euw_settings).unwrap();
        assert!(clash.multi_opgg_url.unwrap().starts_with("https://www.op.gg/multisearch/euw?"));
    }
}
