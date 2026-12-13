use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionState {
    pub lcu_connected: bool,
    pub lcu_port: Option<u16>,
    pub live_client_connected: bool,
    pub detected_platform: Option<String>,
    pub active_region: String,
    pub lockfile_source: Option<String>,
}

impl Default for ConnectionState {
    fn default() -> Self {
        Self {
            lcu_connected: false,
            lcu_port: None,
            live_client_connected: false,
            detected_platform: None,
            active_region: "na".to_string(),
            lockfile_source: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EnemySource {
    Ranked5sChampSelect,
    CustomLobby,
    ClashScouting,
    GameflowLoading,
    LiveClientApi,
    ManualPaste,
    Simulator,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EnemyVisibility {
    Visible,
    Hidden,
    Unresolved,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EnemySlot {
    pub slot_index: usize,
    pub riot_id: Option<String>,
    pub display_label: String,
    pub position: Option<String>,
    pub champion_name: Option<String>,
    pub visibility: EnemyVisibility,
    pub source: EnemySource,
    pub opgg_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub auto_open: bool,
    pub region_override: Option<String>,
    pub lockfile_path_override: Option<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            auto_open: true,
            region_override: None,
            lockfile_path_override: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    pub connection: ConnectionState,
    pub queue_id: Option<u32>,
    pub queue_label: String,
    pub gameflow_phase: String,
    pub session_key: Option<String>,
    pub enemies: Vec<EnemySlot>,
    pub multi_opgg_url: Option<String>,
    pub auto_opened_for_session: bool,
    pub last_auto_open_message: Option<String>,
    pub simulator_scenario: Option<String>,
    pub settings: AppSettings,
    pub status_message: String,
}

impl Default for AppSnapshot {
    fn default() -> Self {
        Self {
            connection: ConnectionState::default(),
            queue_id: None,
            queue_label: "Not in queue".to_string(),
            gameflow_phase: "Disconnected".to_string(),
            session_key: None,
            enemies: Vec::new(),
            multi_opgg_url: None,
            auto_opened_for_session: false,
            last_auto_open_message: None,
            simulator_scenario: None,
            settings: AppSettings::default(),
            status_message: "Waiting for League Client or active match...".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ParsedPasteResult {
    pub riot_ids: Vec<String>,
    pub multi_opgg_url: Option<String>,
    pub region: String,
}
