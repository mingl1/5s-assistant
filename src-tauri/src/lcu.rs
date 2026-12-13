use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use futures_util::{SinkExt, StreamExt};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use thiserror::Error;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::Connector;

#[derive(Debug, Error)]
pub enum LcuError {
    #[error("invalid lockfile format")]
    InvalidLockfile,
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("unexpected status {0}")]
    Status(u16),
    #[error("tls error: {0}")]
    Tls(String),
    #[error("websocket error: {0}")]
    WebSocket(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockfileData {
    pub process_name: String,
    pub pid: u32,
    pub port: u16,
    pub password: String,
    pub protocol: String,
}

pub fn parse_lockfile_contents(contents: &str) -> Result<LockfileData, LcuError> {
    let parts: Vec<&str> = contents.trim().split(':').collect();
    if parts.len() != 5 {
        return Err(LcuError::InvalidLockfile);
    }
    let pid = parts[1]
        .parse::<u32>()
        .map_err(|_| LcuError::InvalidLockfile)?;
    let port = parts[2]
        .parse::<u16>()
        .map_err(|_| LcuError::InvalidLockfile)?;
    let password = parts[3].trim().to_string();
    let protocol = parts[4].trim().to_string();
    if password.is_empty() || protocol.is_empty() {
        return Err(LcuError::InvalidLockfile);
    }
    Ok(LockfileData {
        process_name: parts[0].trim().to_string(),
        pid,
        port,
        password,
        protocol,
    })
}

fn candidate_lockfile_paths(override_path: Option<&str>) -> Vec<String> {
    let mut paths = Vec::new();
    if let Some(custom) = override_path.map(str::trim).filter(|s| !s.is_empty()) {
        paths.push(custom.to_string());
    }

    #[cfg(target_os = "windows")]
    {
        paths.push(r"C:\Riot Games\League of Legends\lockfile".to_string());
        paths.push(r"D:\Riot Games\League of Legends\lockfile".to_string());
        paths.push(r"C:\Program Files\Riot Games\League of Legends\lockfile".to_string());
        paths.push(r"C:\Program Files (x86)\Riot Games\League of Legends\lockfile".to_string());
    }

    #[cfg(target_os = "macos")]
    {
        paths.push("/Applications/League of Legends.app/Contents/LoL/lockfile".to_string());
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(home) = std::env::var("HOME") {
            paths.push(format!("{home}/Games/league-of-legends/drive_c/Riot Games/League of Legends/lockfile"));
        }
    }

    paths
}

/// Discovers League Client credentials via override path, default OS lockfile locations,
/// or running `LeagueClientUx` process arguments (`--app-port`, `--remoting-auth-token`).
pub fn discover_lockfile(override_path: Option<&str>) -> Option<(LockfileData, String)> {
    for path in candidate_lockfile_paths(override_path) {
        if Path::new(&path).is_file() {
            if let Ok(raw) = std::fs::read_to_string(&path) {
                if let Ok(parsed) = parse_lockfile_contents(&raw) {
                    return Some((parsed, path));
                }
            }
        }
    }

    discover_from_running_process()
}

fn discover_from_running_process() -> Option<(LockfileData, String)> {
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::new().with_cmd(UpdateKind::Always),
    );

    for (pid, proc_) in sys.processes() {
        let name = proc_.name().to_string_lossy();
        if !name.eq_ignore_ascii_case("LeagueClientUx")
            && !name.eq_ignore_ascii_case("LeagueClientUx.exe")
        {
            continue;
        }
        let mut port: Option<u16> = None;
        let mut token: Option<String> = None;
        for arg in proc_.cmd() {
            let s = arg.to_string_lossy();
            if let Some(p) = s.strip_prefix("--app-port=") {
                port = p.trim_matches('"').parse::<u16>().ok();
            } else if let Some(t) = s.strip_prefix("--remoting-auth-token=") {
                token = Some(t.trim_matches('"').to_string());
            }
        }
        if let (Some(port), Some(password)) = (port, token) {
            return Some((
                LockfileData {
                    process_name: name.to_string(),
                    pid: pid.as_u32(),
                    port,
                    password,
                    protocol: "https".to_string(),
                },
                "process:LeagueClientUx".to_string(),
            ));
        }
    }

    None
}

#[derive(Clone)]
pub struct LcuClient {
    base_url: String,
    auth_header: String,
    port: u16,
    http: reqwest::Client,
}

impl LcuClient {
    pub fn new(lockfile: &LockfileData) -> Result<Self, LcuError> {
        let token = STANDARD.encode(format!("riot:{}", lockfile.password));
        let auth_header = format!("Basic {token}");

        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&auth_header).map_err(|_| LcuError::InvalidLockfile)?,
        );

        let http = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .default_headers(headers)
            .timeout(Duration::from_secs(3))
            .build()?;

        Ok(Self {
            base_url: format!("https://127.0.0.1:{}", lockfile.port),
            auth_header,
            port: lockfile.port,
            http,
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub async fn get_json(&self, path: &str) -> Result<Value, LcuError> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self.http.get(&url).send().await?;
        let status = resp.status();
        if !status.is_success() {
            return Err(LcuError::Status(status.as_u16()));
        }
        Ok(resp.json::<Value>().await?)
    }

    pub async fn get_current_summoner(&self) -> Option<(Option<String>, Option<i64>)> {
        let v = self.get_json("/lol-summoner/v1/current-summoner").await.ok()?;
        let puuid = v
            .get("puuid")
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);
        let sid = v.get("summonerId").and_then(|x| x.as_i64());
        Some((puuid, sid))
    }

    pub async fn get_region_platform(&self) -> Option<String> {
        let v = self.get_json("/riotclient/region-locale").await.ok()?;
        v.get("region")
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
    }

    pub async fn get_gameflow_phase(&self) -> Result<String, LcuError> {
        let v = self.get_json("/lol-gameflow/v1/gameflow-phase").await?;
        Ok(v.as_str().unwrap_or("None").to_string())
    }

    pub async fn get_gameflow_session(&self) -> Option<Value> {
        self.get_json("/lol-gameflow/v1/session").await.ok()
    }

    pub async fn get_champ_select_session(&self) -> Option<Value> {
        self.get_json("/lol-champ-select/v1/session").await.ok()
    }

    pub async fn get_lobby(&self) -> Option<Value> {
        self.get_json("/lol-lobby/v2/lobby").await.ok()
    }

    pub async fn get_clash_tournament_summary(&self) -> Option<Value> {
        self.get_json("/lol-clash/v1/tournament-summary").await.ok()
    }

    pub async fn get_clash_bracket(&self, bracket_id: &str) -> Option<Value> {
        self.get_json(&format!("/lol-clash/v1/bracket/{bracket_id}"))
            .await
            .ok()
    }

    pub async fn get_clash_roster(&self, roster_id: &str) -> Option<Value> {
        self.get_json(&format!("/lol-clash/v1/roster/{roster_id}"))
            .await
            .ok()
    }

    pub async fn resolve_summoner_riot_id(
        &self,
        puuid: Option<&str>,
        summoner_id: Option<i64>,
    ) -> Option<String> {
        if let Some(p) = puuid.filter(|s| !s.is_empty()) {
            for endpoint in [
                format!("/lol-summoner/v2/summoners/puuid/{p}"),
                format!("/lol-summoner/v1/summoners-by-puuid-cached/{p}"),
            ] {
                if let Ok(v) = self.get_json(&endpoint).await {
                    if let Some(rid) = crate::resolver::format_riot_id_from_value(&v) {
                        return Some(rid);
                    }
                }
            }
        }

        if let Some(sid) = summoner_id.filter(|&id| id > 0) {
            if let Ok(v) = self
                .get_json(&format!("/lol-summoner/v1/summoners/{sid}"))
                .await
            {
                if let Some(rid) = crate::resolver::format_riot_id_from_value(&v) {
                    return Some(rid);
                }
                if let Some(resolved_puuid) = v.get("puuid").and_then(|x| x.as_str()) {
                    if let Ok(v2) = self
                        .get_json(&format!("/lol-summoner/v2/summoners/puuid/{resolved_puuid}"))
                        .await
                    {
                        if let Some(rid) = crate::resolver::format_riot_id_from_value(&v2) {
                            return Some(rid);
                        }
                    }
                }
            }
        }

        None
    }

    /// Connects to the local LCU WebSocket and forwards relevant event triggers to `tx`.
    pub async fn run_websocket_listener(&self, tx: mpsc::Sender<String>) -> Result<(), LcuError> {
        let ws_url = format!("wss://127.0.0.1:{}/", self.port);
        let mut req = ws_url
            .into_client_request()
            .map_err(|e| LcuError::WebSocket(e.to_string()))?;
        req.headers_mut().insert(
            AUTHORIZATION,
            HeaderValue::from_str(&self.auth_header)
                .map_err(|e| LcuError::WebSocket(e.to_string()))?,
        );

        let tls = native_tls::TlsConnector::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .map_err(|e| LcuError::Tls(e.to_string()))?;

        let (ws_stream, _) =
            tokio_tungstenite::connect_async_tls_with_config(req, None, false, Some(Connector::NativeTls(tls)))
                .await
                .map_err(|e| LcuError::WebSocket(e.to_string()))?;

        let (mut write, mut read) = ws_stream.split();
        let topics = [
            "OnJsonApiEvent_lol-gameflow_v1_gameflow-phase",
            "OnJsonApiEvent_lol-gameflow_v1_session",
            "OnJsonApiEvent_lol-champ-select_v1_session",
            "OnJsonApiEvent_lol-lobby_v2_lobby",
            "OnJsonApiEvent_lol-clash_v1_tournament-summary",
        ];

        for topic in topics {
            let sub = serde_json::json!([5, topic]).to_string();
            write
                .send(Message::Text(sub))
                .await
                .map_err(|e| LcuError::WebSocket(e.to_string()))?;
        }

        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(txt)) => {
                    if !txt.is_empty() && tx.try_send(txt.to_string()).is_err() {
                        // Drop bursts if consumer is already busy polling
                    }
                }
                Ok(Message::Close(_)) => break,
                Err(e) => return Err(LcuError::WebSocket(e.to_string())),
                _ => {}
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_lockfile() {
        let raw = "LeagueClient:12345:54321:superSecretToken:https";
        let data = parse_lockfile_contents(raw).unwrap();
        assert_eq!(data.process_name, "LeagueClient");
        assert_eq!(data.pid, 12345);
        assert_eq!(data.port, 54321);
        assert_eq!(data.password, "superSecretToken");
        assert_eq!(data.protocol, "https");
    }

    #[test]
    fn rejects_malformed_lockfile() {
        assert!(parse_lockfile_contents("bad:lockfile").is_err());
        assert!(parse_lockfile_contents("LeagueClient:abc:54321:tok:https").is_err());
        assert!(parse_lockfile_contents("LeagueClient:12:54321::https").is_err());
    }
}
