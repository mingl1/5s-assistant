import { X } from "lucide-react";
import { useState } from "react";
import type { AppSettings } from "../types";

interface SettingsModalProps {
  settings: AppSettings;
  lockfileSource: string | null;
  onSave: (next: AppSettings) => void;
  onClose: () => void;
}

export function SettingsModal({
  settings,
  lockfileSource,
  onSave,
  onClose,
}: SettingsModalProps) {
  const [lockfilePath, setLockfilePath] = useState(
    settings.lockfilePathOverride ?? ""
  );
  const [autoOpen, setAutoOpen] = useState(settings.autoOpen);

  const handleSave = () => {
    onSave({
      ...settings,
      autoOpen,
      lockfilePathOverride: lockfilePath.trim() ? lockfilePath.trim() : null,
    });
    onClose();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-xs">
      <div className="w-full max-w-md rounded-xl border border-slate-700/80 bg-[#121722] p-4 shadow-2xl">
        <div className="flex items-center justify-between">
          <h3 className="text-sm font-semibold text-slate-100">Settings</h3>
          <button
            type="button"
            onClick={onClose}
            className="rounded-md p-1 text-slate-400 hover:bg-slate-800 hover:text-slate-200"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="mt-4 space-y-4">
          <label className="flex items-start gap-3 cursor-pointer">
            <input
              type="checkbox"
              checked={autoOpen}
              onChange={(e) => setAutoOpen(e.target.checked)}
              className="mt-0.5 h-4 w-4 rounded border-slate-700 bg-[#0b0e14] accent-amber-500"
            />
            <div>
              <div className="text-xs font-medium text-slate-200">
                Auto-open enemy Multi-OP.GG once per Champ Select
              </div>
              <p className="mt-0.5 text-[11px] text-slate-400">
                Opens your default browser automatically the first time Champ Select
                starts and enemy names are visible (Ranked 5s, Custom, Clash). Flex
                and Draft hide names in Champ Select, so open Multi-OP.GG manually
                after the match loads.
              </p>
            </div>
          </label>

          <div>
            <label
              htmlFor="lockfile-path"
              className="block text-xs font-medium text-slate-200"
            >
              Custom League lockfile path (optional)
            </label>
            <p className="mt-0.5 text-[11px] text-slate-400">
              Leave empty to auto-detect from default install folders or the running
              LeagueClientUx process.
            </p>
            <input
              id="lockfile-path"
              type="text"
              value={lockfilePath}
              onChange={(e) => setLockfilePath(e.target.value)}
              placeholder="C:\Riot Games\League of Legends\lockfile"
              className="mt-1.5 w-full rounded-lg border border-slate-700 bg-[#0b0e14] px-2.5 py-1.5 font-mono text-xs text-slate-200 placeholder:text-slate-600 focus:border-amber-500/60 focus:outline-none"
            />
            {lockfileSource && (
              <p className="mt-1 font-mono text-[10px] text-slate-500">
                Active source: {lockfileSource}
              </p>
            )}
          </div>
        </div>

        <div className="mt-5 flex justify-end gap-2">
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-xs font-medium text-slate-300 hover:bg-slate-800"
          >
            Cancel
          </button>
          <button
            type="button"
            onClick={handleSave}
            className="rounded-lg bg-amber-500 px-3.5 py-1.5 text-xs font-semibold text-slate-950 hover:bg-amber-400"
          >
            Save
          </button>
        </div>
      </div>
    </div>
  );
}
