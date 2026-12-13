use crate::models::EnemySource;
use std::collections::{HashSet, VecDeque};

const MAX_REMEMBERED_SESSIONS: usize = 64;

/// Ensures auto-open triggers at most once per distinct lobby / champ select / match session.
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

    /// Determines whether auto-open should fire for the given session key and enemy count.
    ///
    /// For Custom lobbies (where players join one by one), waits until 5 enemies are present
    /// so we don't pop multiple browser tabs as the lobby fills.
    /// For Champ Select (Ranked 5s), Clash Scouting, Loading Screen, and Live Client API,
    /// fires as soon as at least 1 visible enemy Riot ID is resolved (accounting for Streamer Mode).
    pub fn should_auto_open(
        &self,
        session_key: &str,
        visible_enemy_count: usize,
        source: EnemySource,
        auto_open_enabled: bool,
    ) -> bool {
        if !auto_open_enabled || session_key.is_empty() {
            return false;
        }
        if self.seen.contains(session_key) {
            return false;
        }
        let min_required = match source {
            EnemySource::CustomLobby => 5,
            EnemySource::ManualPaste => return false,
            _ => 1,
        };
        visible_enemy_count >= min_required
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

    #[test]
    fn fires_once_per_ranked5s_champ_select_session() {
        let mut dedup = SessionDeduplicator::new();
        let key = "champselect:710:987654321";

        assert!(dedup.should_auto_open(key, 5, EnemySource::Ranked5sChampSelect, true));
        dedup.mark_opened(key);

        // Subsequent WebSocket ticks for the same session must NOT re-open
        assert!(!dedup.should_auto_open(key, 5, EnemySource::Ranked5sChampSelect, true));
        assert!(dedup.has_opened(key));

        // New game session DOES open
        let key2 = "champselect:710:987654322";
        assert!(dedup.should_auto_open(key2, 3, EnemySource::Ranked5sChampSelect, true));
    }

    #[test]
    fn waits_for_five_enemies_in_custom_lobby() {
        let mut dedup = SessionDeduplicator::new();
        let key = "custom:party-abc";

        assert!(!dedup.should_auto_open(key, 1, EnemySource::CustomLobby, true));
        assert!(!dedup.should_auto_open(key, 4, EnemySource::CustomLobby, true));
        assert!(dedup.should_auto_open(key, 5, EnemySource::CustomLobby, true));
        dedup.mark_opened(key);
        assert!(!dedup.should_auto_open(key, 5, EnemySource::CustomLobby, true));
    }

    #[test]
    fn respects_auto_open_disabled_and_streamer_mode_partial_team() {
        let dedup = SessionDeduplicator::new();
        assert!(!dedup.should_auto_open("champselect:710:1", 5, EnemySource::Ranked5sChampSelect, false));
        // Even if 3 enemies use Streamer Mode, 2 visible enemies still trigger once
        assert!(dedup.should_auto_open("champselect:710:1", 2, EnemySource::Ranked5sChampSelect, true));
        // 0 visible enemies (e.g. Flex champ select) never triggers
        assert!(!dedup.should_auto_open("champselect:440:1", 0, EnemySource::Ranked5sChampSelect, true));
    }
}
