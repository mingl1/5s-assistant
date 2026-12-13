import { Check, Copy, ExternalLink, EyeOff, ShieldAlert, Users } from "lucide-react";
import { useState } from "react";
import type { AppSnapshot, EnemySource } from "../types";

interface EnemyRosterProps {
  snapshot: AppSnapshot;
  onOpenMulti: () => void;
  onOpenSingle: (url: string) => void;
  onCopyUrl: (url: string) => Promise<void>;
}

function sourceBadge(source: EnemySource): { label: string; tone: string } {
  switch (source) {
    case "ranked5s_champ_select":
      return {
        label: "Ranked 5s CS",
        tone: "border-amber-500/30 bg-amber-500/10 text-amber-300",
      };
    case "custom_lobby":
      return {
        label: "Custom Lobby",
        tone: "border-sky-500/30 bg-sky-500/10 text-sky-300",
      };
    case "clash_scouting":
      return {
        label: "Clash Scout",
        tone: "border-purple-500/30 bg-purple-500/10 text-purple-300",
      };
    case "gameflow_loading":
      return {
        label: "Loading Screen",
        tone: "border-cyan-500/30 bg-cyan-500/10 text-cyan-300",
      };
    case "live_client_api":
      return {
        label: "Live API :2999",
        tone: "border-emerald-500/30 bg-emerald-500/10 text-emerald-300",
      };
    case "manual_paste":
      return {
        label: "Pasted",
        tone: "border-slate-700 bg-slate-800 text-slate-300",
      };
    case "simulator":
      return {
        label: "Simulator",
        tone: "border-violet-500/30 bg-violet-500/10 text-violet-300",
      };
  }
}

export function EnemyRoster({
  snapshot,
  onOpenMulti,
  onOpenSingle,
  onCopyUrl,
}: EnemyRosterProps) {
  const [copied, setCopied] = useState(false);

  const visibleCount = snapshot.enemies.filter((e) => e.riotId !== null).length;
  const hiddenCount = snapshot.enemies.filter((e) => e.visibility === "hidden").length;
  const primarySource = snapshot.enemies[0]?.source;
  const badge = primarySource ? sourceBadge(primarySource) : null;

  const handleCopy = async () => {
    if (!snapshot.multiOpggUrl) return;
    await onCopyUrl(snapshot.multiOpggUrl);
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  return (
    <section className="rounded-xl border border-slate-800/90 bg-[#121722] p-3.5 shadow-sm">
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <Users className="h-4 w-4 text-amber-400" />
          <h2 className="text-xs font-semibold uppercase tracking-wider text-slate-300">
            Enemy Team ({visibleCount}/5)
          </h2>
          {badge && (
            <span
              className={`rounded border px-1.5 py-0.5 text-[10px] font-medium ${badge.tone}`}
            >
              {badge.label}
            </span>
          )}
        </div>

        {snapshot.autoOpenedForSession && (
          <span className="inline-flex items-center gap-1 rounded-md border border-emerald-500/30 bg-emerald-500/10 px-2 py-0.5 text-[10px] font-medium text-emerald-300">
            <Check className="h-3 w-3" />
            Auto-opened
          </span>
        )}
      </div>

      <div className="mt-3 space-y-1.5">
        {Array.from({ length: 5 }, (_, idx) => {
          const enemy = snapshot.enemies[idx];
          if (!enemy) {
            return (
              <div
                key={idx}
                className="flex items-center justify-between rounded-lg border border-dashed border-slate-800/90 bg-[#0d111a]/60 px-3 py-2 text-xs text-slate-600"
              >
                <div className="flex items-center gap-2.5">
                  <span className="w-8 font-mono text-[10px] text-slate-600">
                    #{idx + 1}
                  </span>
                  <span>Waiting for enemy player...</span>
                </div>
              </div>
            );
          }

          const isHidden = enemy.visibility === "hidden";

          return (
            <div
              key={idx}
              className={`flex items-center justify-between gap-2 rounded-lg border px-3 py-2 transition ${
                isHidden
                  ? "border-slate-800/80 bg-[#0d111a]/80"
                  : "border-slate-800 bg-[#0e131e] hover:border-slate-700"
              }`}
            >
              <div className="flex min-w-0 items-center gap-2.5">
                <span className="w-8 shrink-0 rounded bg-slate-800/90 py-0.5 text-center font-mono text-[10px] font-semibold text-slate-300">
                  {enemy.position ?? `#${idx + 1}`}
                </span>

                <div className="min-w-0">
                  <div className="flex items-center gap-1.5">
                    {isHidden ? (
                      <>
                        <EyeOff className="h-3.5 w-3.5 shrink-0 text-slate-500" />
                        <span className="truncate text-xs text-slate-500">
                          {enemy.displayLabel}
                        </span>
                      </>
                    ) : (
                      <span className="truncate text-xs font-medium text-slate-100">
                        {enemy.displayLabel}
                      </span>
                    )}
                    {enemy.championName && (
                      <span className="shrink-0 rounded bg-slate-800/80 px-1.5 py-0.5 text-[10px] text-slate-400">
                        {enemy.championName}
                      </span>
                    )}
                  </div>
                </div>
              </div>

              {enemy.opggUrl ? (
                <button
                  type="button"
                  onClick={() => onOpenSingle(enemy.opggUrl!)}
                  className="inline-flex shrink-0 items-center gap-1 rounded-md border border-slate-700/80 bg-slate-900/70 px-2 py-1 text-[11px] font-medium text-slate-300 transition hover:border-amber-500/40 hover:text-amber-300"
                >
                  OP.GG
                  <ExternalLink className="h-3 w-3" />
                </button>
              ) : isHidden ? (
                <span className="shrink-0 text-[10px] font-medium text-slate-500">
                  Skipped
                </span>
              ) : null}
            </div>
          );
        })}
      </div>

      {hiddenCount > 0 && visibleCount === 0 && (
        <div className="mt-2.5 flex items-start gap-2 rounded-lg border border-amber-500/20 bg-amber-500/5 px-2.5 py-2 text-[11px] text-amber-200/90">
          <ShieldAlert className="mt-0.5 h-3.5 w-3.5 shrink-0 text-amber-400" />
          <span>
            Riot hides enemy names during Champ Select in this queue. Multi-OP.GG will
            automatically pull them once the loading screen starts.
          </span>
        </div>
      )}

      <div className="mt-3.5 flex items-center gap-2">
        <button
          type="button"
          disabled={!snapshot.multiOpggUrl}
          onClick={onOpenMulti}
          className="inline-flex flex-1 items-center justify-center gap-2 rounded-lg bg-amber-500 px-3.5 py-2 text-xs font-semibold text-slate-950 shadow-sm transition hover:bg-amber-400 active:scale-[0.99] disabled:cursor-not-allowed disabled:bg-slate-800 disabled:text-slate-500"
        >
          <ExternalLink className="h-3.5 w-3.5" />
          Open Multi-OP.GG {visibleCount > 0 ? `(${visibleCount})` : ""}
        </button>

        <button
          type="button"
          disabled={!snapshot.multiOpggUrl}
          onClick={handleCopy}
          className="inline-flex items-center justify-center gap-1.5 rounded-lg border border-slate-700 bg-slate-900 px-3 py-2 text-xs font-medium text-slate-200 transition hover:border-slate-600 hover:bg-slate-800 disabled:cursor-not-allowed disabled:border-slate-800 disabled:text-slate-600"
        >
          {copied ? (
            <>
              <Check className="h-3.5 w-3.5 text-emerald-400" />
              Copied
            </>
          ) : (
            <>
              <Copy className="h-3.5 w-3.5" />
              Copy URL
            </>
          )}
        </button>
      </div>

      <p className="mt-2.5 text-[11px] text-slate-400">{snapshot.statusMessage}</p>
    </section>
  );
}
