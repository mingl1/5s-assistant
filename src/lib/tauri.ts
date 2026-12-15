import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  INITIAL_SNAPSHOT,
  type AppSettings,
  type AppSnapshot,
  type ParsedPasteResult,
} from "../types";
import { buildMultiOpggUrl, normalizeRegion, parsePastedIgns } from "./opgg";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

let browserSnapshot: AppSnapshot = structuredClone(INITIAL_SNAPSHOT);

export async function getState(): Promise<AppSnapshot> {
  if (!isTauriRuntime()) return browserSnapshot;
  return invoke<AppSnapshot>("get_state");
}

export async function updateSettings(settings: AppSettings): Promise<AppSnapshot> {
  if (!isTauriRuntime()) {
    const activeRegion = normalizeRegion(settings.regionOverride ?? "na");
    browserSnapshot = {
      ...browserSnapshot,
      settings,
      connection: {
        ...browserSnapshot.connection,
        activeRegion,
      },
    };
    return browserSnapshot;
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
