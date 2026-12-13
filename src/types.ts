export type EnemySource =
  | "ranked5s_champ_select"
  | "custom_lobby"
  | "clash_scouting"
  | "gameflow_loading"
  | "live_client_api"
  | "manual_paste"
  | "simulator";

export type EnemyVisibility = "visible" | "hidden" | "unresolved";

export interface ConnectionState {
  lcuConnected: boolean;
  lcuPort: number | null;
  liveClientConnected: boolean;
  detectedPlatform: string | null;
  activeRegion: string;
  lockfileSource: string | null;
}

export interface EnemySlot {
  slotIndex: number;
  riotId: string | null;
  displayLabel: string;
  position: string | null;
  championName: string | null;
  visibility: EnemyVisibility;
  source: EnemySource;
  opggUrl: string | null;
}

export interface AppSettings {
  autoOpen: boolean;
  regionOverride: string | null;
  lockfilePathOverride: string | null;
}

export interface AppSnapshot {
  connection: ConnectionState;
  queueId: number | null;
  queueLabel: string;
  gameflowPhase: string;
  sessionKey: string | null;
  enemies: EnemySlot[];
  multiOpggUrl: string | null;
  autoOpenedForSession: boolean;
  lastAutoOpenMessage: string | null;
  simulatorScenario: string | null;
  settings: AppSettings;
  statusMessage: string;
}

export interface ParsedPasteResult {
  riotIds: string[];
  multiOpggUrl: string | null;
  region: string;
}

export const OPGG_REGIONS: ReadonlyArray<{ slug: string; label: string }> = [
  { slug: "na", label: "NA" },
  { slug: "euw", label: "EUW" },
  { slug: "eune", label: "EUNE" },
  { slug: "kr", label: "KR" },
  { slug: "jp", label: "JP" },
  { slug: "br", label: "BR" },
  { slug: "lan", label: "LAN" },
  { slug: "las", label: "LAS" },
  { slug: "oce", label: "OCE" },
  { slug: "tr", label: "TR" },
  { slug: "ru", label: "RU" },
  { slug: "ph", label: "PH" },
  { slug: "sg", label: "SG" },
  { slug: "th", label: "TH" },
  { slug: "tw", label: "TW" },
  { slug: "vn", label: "VN" },
  { slug: "me", label: "ME" },
];

export const SIMULATOR_SCENARIOS: ReadonlyArray<{
  id: string;
  label: string;
  hint: string;
}> = [
  {
    id: "ranked5s_champ_select",
    label: "Ranked 5s CS",
    hint: "Queue 710 Champ Select (5 visible)",
  },
  {
    id: "custom_lobby",
    label: "Custom 5v5",
    hint: "Pre-draft custom lobby Team 200",
  },
  {
    id: "clash_scouting",
    label: "Clash Scouting",
    hint: "Queue 700 opposing bracket roster",
  },
  {
    id: "flex_loading",
    label: "Flex In-Game (:2999)",
    hint: "Live Client Data API fallback",
  },
  {
    id: "streamer_mode",
    label: "Streamer Mode",
    hint: "Ranked 5s with 2 hidden enemies",
  },
  {
    id: "flex_champ_select_hidden",
    label: "Flex CS (Hidden)",
    hint: "Anonymized Flex Champ Select",
  },
];

export const INITIAL_SNAPSHOT: AppSnapshot = {
  connection: {
    lcuConnected: false,
    lcuPort: null,
    liveClientConnected: false,
    detectedPlatform: null,
    activeRegion: "na",
    lockfileSource: null,
  },
  queueId: null,
  queueLabel: "Not in queue",
  gameflowPhase: "Disconnected",
  sessionKey: null,
  enemies: [],
  multiOpggUrl: null,
  autoOpenedForSession: false,
  lastAutoOpenMessage: null,
  simulatorScenario: null,
  settings: {
    autoOpen: true,
    regionOverride: null,
    lockfilePathOverride: null,
  },
  statusMessage: "Waiting for League Client or active match...",
};
