use crate::models::EnemySource;
use std::collections::{HashSet, VecDeque};

const MAX_REMEMBERED_SESSIONS: usize = 64;

/// Match-scoped auto-open key. Champ select and game load share this id so a
/// later loading-screen roster cannot look like a new session.
pub fn match_auto_open_key(game_id: i64) -> Option<String> {
    if game_id > 0 {
        Some(format!("match:{game_id}"))
    } else {
        None
    }
}

/// Ensures auto-open triggers at most once per match, and only during Champ Select.
#[derive(Debug, Default)]
pub struct SessionDeduplicator {
    seen: HashSet<String>,
    order: VecDeque<String>,
    last_opened: Option<String>,
}

impl SessionDeduplicator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Auto-open fires only while `phase == "ChampSelect"`, once per real `gameId`,
    /// the first time during that champ select when the visible-enemy threshold is met.
    ///
    /// Loading screen, in-game, Live Client, Custom lobby, and Clash scouting never
    /// auto-open. `gameId == 0` waits for a real id before marking opened.
    /// Custom Champ Select still waits for 5 visible enemies.
    pub fn should_auto_open(
        &self,
        phase: &str,
        game_id: i64,
        visible_enemy_count: usize,
        source: EnemySource,
        auto_open_enabled: bool,
    ) -> bool {
        if !auto_open_enabled || phase != "ChampSelect" {
            return false;
        }
        let Some(match_key) = match_auto_open_key(game_id) else {
            return false;
        };
        if self.seen.contains(&match_key) {
            return false;
        }
        match source {
            EnemySource::GameflowLoading
            | EnemySource::LiveClientApi
            | EnemySource::ManualPaste => false,
            EnemySource::CustomLobby => visible_enemy_count >= 5,
            EnemySource::Ranked5sChampSelect | EnemySource::ClashScouting => {
                visible_enemy_count >= 1
            }
        }
    }

    pub fn mark_opened(&mut self, session_key: impl Into<String>) {
        let key = session_key.into();
        if self.seen.insert(key.clone()) {
            self.order.push_back(key.clone());
            while self.order.len() > MAX_REMEMBERED_SESSIONS {
                if let Some(oldest) = self.order.pop_front() {
                    self.seen.remove(&oldest);
                }
            }
        }
        self.last_opened = Some(key);
    }

    pub fn has_opened(&self, session_key: &str) -> bool {
        self.seen.contains(session_key)
    }

    pub fn last_opened(&self) -> Option<&str> {
        self.last_opened.as_deref()
    }

    pub fn reset(&mut self) {
        self.seen.clear();
        self.order.clear();
        self.last_opened = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::opgg::build_multi_opgg_url;

    #[test]
    fn ranked5s_opens_once_in_champ_select_not_on_game_load() {
        let mut dedup = SessionDeduplicator::new();
        let game_id = 987654321;
        let match_key = match_auto_open_key(game_id).unwrap();

        assert!(dedup.should_auto_open(
            "ChampSelect",
            game_id,
            5,
            EnemySource::Ranked5sChampSelect,
            true
        ));
        dedup.mark_opened(match_key.clone());

        assert!(!dedup.should_auto_open(
            "ChampSelect",
            game_id,
            5,
            EnemySource::Ranked5sChampSelect,
            true
        ));
        assert!(dedup.has_opened(&match_key));

        // Same match must not reopen when the loading screen / live client resolve names.
        assert!(!dedup.should_auto_open(
            "GameStart",
            game_id,
            5,
            EnemySource::GameflowLoading,
            true
        ));
        assert!(!dedup.should_auto_open(
            "InProgress",
            game_id,
            5,
            EnemySource::LiveClientApi,
            true
        ));
        assert!(!dedup.should_auto_open(
            "Reconnect",
            game_id,
            5,
            EnemySource::GameflowLoading,
            true
        ));

        // A later match still opens on its own Champ Select entry.
        assert!(dedup.should_auto_open(
            "ChampSelect",
            987654322,
            3,
            EnemySource::Ranked5sChampSelect,
            true
        ));
    }

    #[test]
    fn waits_for_real_game_id_before_marking_opened() {
        let dedup = SessionDeduplicator::new();
        assert!(match_auto_open_key(0).is_none());
        assert!(!dedup.should_auto_open(
            "ChampSelect",
            0,
            5,
            EnemySource::Ranked5sChampSelect,
            true
        ));
        assert!(dedup.should_auto_open(
            "ChampSelect",
            42,
            5,
            EnemySource::Ranked5sChampSelect,
            true
        ));
    }

    #[test]
    fn flex_champ_select_and_game_load_never_auto_open() {
        let dedup = SessionDeduplicator::new();
        // Flex hides names in Champ Select.
        assert!(!dedup.should_auto_open(
            "ChampSelect",
            440001,
            0,
            EnemySource::Ranked5sChampSelect,
            true
        ));
        // Names appear at loading screen / in-game, but auto-open stays off.
        assert!(!dedup.should_auto_open(
            "GameStart",
            440001,
            5,
            EnemySource::GameflowLoading,
            true
        ));
        assert!(!dedup.should_auto_open(
            "InProgress",
            440001,
            5,
            EnemySource::LiveClientApi,
            true
        ));
    }

    #[test]
    fn custom_opens_in_champ_select_not_lobby_or_game_load() {
        let mut dedup = SessionDeduplicator::new();
        let game_id = 1001;

        assert!(!dedup.should_auto_open("Lobby", game_id, 5, EnemySource::CustomLobby, true));
        assert!(!dedup.should_auto_open(
            "ChampSelect",
            game_id,
            4,
            EnemySource::CustomLobby,
            true
        ));
        assert!(dedup.should_auto_open(
            "ChampSelect",
            game_id,
            5,
            EnemySource::CustomLobby,
            true
        ));
        dedup.mark_opened(match_auto_open_key(game_id).unwrap());
        assert!(!dedup.should_auto_open(
            "ChampSelect",
            game_id,
            5,
            EnemySource::CustomLobby,
            true
        ));
        assert!(!dedup.should_auto_open(
            "GameStart",
            game_id,
            5,
            EnemySource::GameflowLoading,
            true
        ));
    }

    #[test]
    fn clash_opens_in_champ_select_not_scouting_or_game_load() {
        let dedup = SessionDeduplicator::new();
        assert!(!dedup.should_auto_open(
            "ClashScouting",
            7001,
            5,
            EnemySource::ClashScouting,
            true
        ));
        assert!(dedup.should_auto_open(
            "ChampSelect",
            7001,
            5,
            EnemySource::ClashScouting,
            true
        ));
        assert!(!dedup.should_auto_open(
            "InProgress",
            7001,
            5,
            EnemySource::GameflowLoading,
            true
        ));
    }

    #[test]
    fn live_client_fallback_with_empty_lcu_session_does_not_auto_open() {
        let dedup = SessionDeduplicator::new();
        assert!(!dedup.should_auto_open(
            "InProgress",
            0,
            5,
            EnemySource::LiveClientApi,
            true
        ));
        assert!(!dedup.should_auto_open(
            "GameStart",
            555001,
            5,
            EnemySource::LiveClientApi,
            true
        ));
        assert!(!dedup.should_auto_open(
            "ChampSelect",
            555001,
            5,
            EnemySource::LiveClientApi,
            true
        ));
    }

    #[test]
    fn respects_auto_open_disabled_and_streamer_mode_partial_team() {
        let dedup = SessionDeduplicator::new();
        assert!(!dedup.should_auto_open(
            "ChampSelect",
            1,
            5,
            EnemySource::Ranked5sChampSelect,
            false
        ));
        // Even if 3 enemies use Streamer Mode, 2 visible enemies still trigger once
        assert!(dedup.should_auto_open(
            "ChampSelect",
            1,
            2,
            EnemySource::Ranked5sChampSelect,
            true
        ));
        // 0 visible enemies (e.g. Flex champ select) never triggers
        assert!(!dedup.should_auto_open(
            "ChampSelect",
            1,
            0,
            EnemySource::Ranked5sChampSelect,
            true
        ));
    }

    #[test]
    fn manual_multi_opgg_url_still_builds_during_in_progress() {
        let dedup = SessionDeduplicator::new();
        let ids = vec![
            "EnemyTop#NA1".to_string(),
            "EnemyJgl#NA1".to_string(),
            "EnemyMid#NA1".to_string(),
            "EnemyBot#NA1".to_string(),
            "EnemySup#NA1".to_string(),
        ];
        let url = build_multi_opgg_url("na", &ids).expect("manual URL");
        assert!(url.starts_with("https://www.op.gg/multisearch/na?summoners="));
        // Auto-open is off in-game; the constructed URL is what Open Multi-OP.GG uses.
        assert!(!dedup.should_auto_open(
            "InProgress",
            888999,
            ids.len(),
            EnemySource::GameflowLoading,
            true
        ));
    }
}
