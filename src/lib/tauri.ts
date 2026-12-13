import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  INITIAL_SNAPSHOT,
  type AppSettings,
  type AppSnapshot,
  type ParsedPasteResult,
} from "../types";
import { buildMultiOpggUrl, buildProfileOpggUrl, normalizeRegion, parsePastedIgns } from "./opgg";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

// Lightweight browser-only fallback state so `npm run dev` in a standard browser remains interactive.
let browserSnapshot: AppSnapshot = structuredClone(INITIAL_SNAPSHOT);

function buildBrowserSim(scenario: string | null): AppSnapshot {
  const region = normalizeRegion(
    browserSnapshot.settings.regionOverride ?? "na"
  );
  if (!scenario) {
    browserSnapshot = {
      ...structuredClone(INITIAL_SNAPSHOT),
      settings: browserSnapshot.settings,
      connection: {
        ...INITIAL_SNAPSHOT.connection,
        activeRegion: region,
      },
    };
    return browserSnapshot;
  }

  const samples: Record<string, { queueId: number; label: string; phase: string; ids: (string | null)[] }> = {
    ranked5s_champ_select: {
      queueId: 710,
      label: "Ranked 5s",
      phase: "ChampSelect",
      ids: ["SolarBacca#NA1", "Blaber#NA1", "APA#NA1", "Yeon#NA1", "CoreJJ#NA1"],
    },
    custom_lobby: {
      queueId: 0,
      label: "Custom 5v5",
      phase: "Lobby",
      ids: ["Impact#NA1", "River#NA1", "Quid#NA1", "Massu#NA1", "Busio#NA1"],
    },
    clash_scouting: {
      queueId: 700,
      label: "Clash",
      phase: "ClashScouting",
      ids: ["Bwipo#NA1", "Inspired#NA1", "Quad#NA1", "Berserker#NA1", "Vulcan#NA1"],
    },
    flex_loading: {
      queueId: 440,
      label: "Ranked Flex",
      phase: "InProgress",
      ids: ["Dhokla#NA1", "Contractz#NA1", "Palafox#NA1", "FBI#NA1", "Huhi#NA1"],
    },
    streamer_mode: {
      queueId: 710,
      label: "Ranked 5s",
      phase: "ChampSelect",
      ids: ["Sniper#NA1", null, "Jojo#NA1", null, "Eyla#NA1"],
    },
    flex_champ_select_hidden: {
      queueId: 440,
      label: "Ranked Flex",
      phase: "ChampSelect",
      ids: [null, null, null, null, null],
    },
  };

  const s = samples[scenario];
  if (!s) return browserSnapshot;

  const positions = ["TOP", "JGL", "MID", "BOT", "SUP"];
  const enemies = s.ids.map((rid, idx) => ({
    slotIndex: idx,
    riotId: rid,
    displayLabel: rid ?? "Hidden by Riot / Streamer Mode",
    position: s.queueId === 0 ? null : positions[idx],
    championName: null,
    visibility: (rid ? "visible" : "hidden") as "visible" | "hidden",
    source: (scenario === "flex_loading"
      ? "live_client_api"
      : scenario === "custom_lobby"
        ? "custom_lobby"
        : scenario === "clash_scouting"
          ? "clash_scouting"
          : "ranked5s_champ_select") as AppSnapshot["enemies"][number]["source"],
    opggUrl: rid ? buildProfileOpggUrl(region, rid) : null,
  }));

  const visibleIds = enemies.map((e) => e.riotId).filter((x): x is string => Boolean(x));
  browserSnapshot = {
    ...browserSnapshot,
    connection: {
      lcuConnected: true,
      lcuPort: 54321,
      liveClientConnected: scenario === "flex_loading",
      detectedPlatform: "NA1",
      activeRegion: region,
      lockfileSource: "simulator",
    },
    queueId: s.queueId,
    queueLabel: s.label,
    gameflowPhase: s.phase,
    sessionKey: `sim:${scenario}`,
    enemies,
    multiOpggUrl: buildMultiOpggUrl(region, visibleIds),
    simulatorScenario: scenario,
    statusMessage:
      visibleIds.length > 0
        ? `Simulated ${s.label} — ${visibleIds.length} visible enemies resolved.`
        : `${s.label} hides enemy names in Champ Select until loading screen.`,
  };
  return browserSnapshot;
}

export async function getState(): Promise<AppSnapshot> {
  if (!isTauriRuntime()) return browserSnapshot;
  return invoke<AppSnapshot>("get_state");
}

export async function updateSettings(settings: AppSettings): Promise<AppSnapshot> {
  if (!isTauriRuntime()) {
    browserSnapshot = { ...browserSnapshot, settings };
    return buildBrowserSim(browserSnapshot.simulatorScenario);
  }
  return invoke<AppSnapshot>("update_settings", { settings });
}

export async function openUrl(url: string): Promise<void> {
  if (!isTauriRuntime()) {
    window.open(url, "_blank", "noopener,noreferrer");
    return;
  }
  await invoke("open_url", { url });
}

export async function openMultiOpgg(): Promise<string> {
  if (!isTauriRuntime()) {
    if (!browserSnapshot.multiOpggUrl) {
      throw new Error("No visible enemy Riot IDs detected yet.");
    }
    window.open(browserSnapshot.multiOpggUrl, "_blank", "noopener,noreferrer");
    return browserSnapshot.multiOpggUrl;
  }
  return invoke<string>("open_multi_opgg");
}

export async function parseAndBuildPaste(
  raw: string,
  region?: string
): Promise<ParsedPasteResult> {
  if (!isTauriRuntime()) {
    const activeRegion = normalizeRegion(
      region ?? browserSnapshot.connection.activeRegion
    );
    const riotIds = parsePastedIgns(raw);
    return {
      riotIds,
      multiOpggUrl: buildMultiOpggUrl(activeRegion, riotIds),
      region: activeRegion,
    };
  }
  return invoke<ParsedPasteResult>("parse_and_build_paste", { raw, region });
}

export async function setSimulation(scenario: string | null): Promise<AppSnapshot> {
  if (!isTauriRuntime()) {
    return buildBrowserSim(scenario);
  }
  return invoke<AppSnapshot>("set_simulation", { scenario });
}

export async function refreshNow(): Promise<AppSnapshot> {
  if (!isTauriRuntime()) return browserSnapshot;
  return invoke<AppSnapshot>("refresh_now");
}

export async function subscribeState(
  onUpdate: (snapshot: AppSnapshot) => void
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<AppSnapshot>("app-state-updated", (event) => {
    onUpdate(event.payload);
  });
}
