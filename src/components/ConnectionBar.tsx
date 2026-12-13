import { RefreshCw, Settings, Zap } from "lucide-react";
import { OPGG_REGIONS, type AppSnapshot } from "../types";

interface ConnectionBarProps {
  snapshot: AppSnapshot;
  refreshing: boolean;
  onToggleAutoOpen: (next: boolean) => void;
  onChangeRegion: (regionOverride: string | null) => void;
  onRefresh: () => void;
  onOpenSettings: () => void;
}

export function ConnectionBar({
  snapshot,
  refreshing,
  onToggleAutoOpen,
  onChangeRegion,
  onRefresh,
  onOpenSettings,
}: ConnectionBarProps) {
  const { connection, settings, queueLabel, gameflowPhase, simulatorScenario } = snapshot;

  const isQueueActive = snapshot.queueId !== null || gameflowPhase !== "Disconnected";

  return (
    <header className="rounded-xl border border-slate-800/90 bg-[#121722] p-3 shadow-sm">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-2.5 min-w-0">
          <div className="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border border-amber-500/40 bg-amber-500/10 text-sm font-bold text-amber-400">
            5s
          </div>
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <h1 className="truncate text-sm font-semibold tracking-tight text-slate-100">
                5s Assistant
              </h1>
              {simulatorScenario && (
                <span className="rounded bg-violet-500/20 px-1.5 py-0.5 text-[10px] font-medium text-violet-300 border border-violet-500/30">
                  SIM
                </span>
              )}
            </div>
            <div className="mt-0.5 flex items-center gap-1.5 text-[11px] text-slate-400">
              <span className="inline-flex items-center gap-1">
                <span
                  className={`h-1.5 w-1.5 rounded-full ${
                    connection.lcuConnected ? "bg-emerald-400" : "bg-slate-600"
                  }`}
                />
                LCU
              </span>
              <span className="text-slate-700">•</span>
              <span className="inline-flex items-center gap-1">
                <span
                  className={`h-1.5 w-1.5 rounded-full ${
                    connection.liveClientConnected ? "bg-emerald-400" : "bg-slate-600"
                  }`}
                />
                Live :2999
              </span>
            </div>
          </div>
        </div>

        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={onRefresh}
            disabled={refreshing}
            title="Refresh League status"
            className="rounded-lg border border-slate-800 bg-slate-900/70 p-1.5 text-slate-400 transition hover:border-slate-700 hover:text-slate-200 disabled:opacity-50"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${refreshing ? "animate-spin" : ""}`} />
          </button>
          <button
            type="button"
            onClick={onOpenSettings}
            title="Settings & Lockfile override"
            className="rounded-lg border border-slate-800 bg-slate-900/70 p-1.5 text-slate-400 transition hover:border-slate-700 hover:text-slate-200"
          >
            <Settings className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      <div className="mt-2.5 flex flex-wrap items-center justify-between gap-2 border-t border-slate-800/80 pt-2.5">
        <div className="flex items-center gap-1.5">
          <span
            className={`inline-flex items-center rounded-md px-2 py-0.5 text-[11px] font-medium border ${
              isQueueActive
                ? "border-amber-500/30 bg-amber-500/10 text-amber-300"
                : "border-slate-800 bg-slate-900/60 text-slate-400"
            }`}
          >
            {queueLabel}
          </span>
          <span className="rounded-md border border-slate-800 bg-slate-900/60 px-2 py-0.5 text-[11px] text-slate-300">
            {gameflowPhase}
          </span>
        </div>

        <div className="flex items-center gap-2">
          <label className="flex items-center gap-1 text-[11px] text-slate-400">
            <span className="sr-only">OP.GG Region</span>
            <select
              value={settings.regionOverride ?? "__auto__"}
              onChange={(e) => {
                const val = e.target.value;
                onChangeRegion(val === "__auto__" ? null : val);
              }}
              className="rounded-md border border-slate-700/80 bg-[#0b0e14] px-2 py-1 text-[11px] font-medium text-slate-200 focus:border-amber-500/60 focus:outline-none"
            >
              <option value="__auto__">
                Auto ({connection.activeRegion.toUpperCase()})
              </option>
              {OPGG_REGIONS.map((r) => (
                <option key={r.slug} value={r.slug}>
                  {r.label}
                </option>
              ))}
            </select>
          </label>

          <button
            type="button"
            role="switch"
            aria-checked={settings.autoOpen}
            onClick={() => onToggleAutoOpen(!settings.autoOpen)}
            className={`inline-flex items-center gap-1.5 rounded-md border px-2 py-1 text-[11px] font-medium transition ${
              settings.autoOpen
                ? "border-emerald-500/40 bg-emerald-500/10 text-emerald-300"
                : "border-slate-700/80 bg-slate-900/60 text-slate-400 hover:text-slate-200"
            }`}
            title="Automatically open enemy Multi-OP.GG once per lobby / draft / match"
          >
            <Zap className="h-3 w-3" />
            Auto-Open {settings.autoOpen ? "ON" : "OFF"}
          </button>
        </div>
      </div>
    </header>
  );
}
