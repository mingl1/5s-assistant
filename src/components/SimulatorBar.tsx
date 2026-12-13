import { ChevronDown, ChevronUp, FlaskConical, RotateCcw } from "lucide-react";
import { useState } from "react";
import { SIMULATOR_SCENARIOS } from "../types";

interface SimulatorBarProps {
  activeScenario: string | null;
  onSelectScenario: (scenario: string | null) => void;
}

export function SimulatorBar({
  activeScenario,
  onSelectScenario,
}: SimulatorBarProps) {
  const [expanded, setExpanded] = useState(Boolean(activeScenario));

  return (
    <footer className="rounded-xl border border-slate-800/70 bg-[#0f131d] px-3 py-2">
      <div className="flex items-center justify-between">
        <button
          type="button"
          onClick={() => setExpanded((v) => !v)}
          className="inline-flex items-center gap-1.5 text-[11px] font-medium text-slate-400 transition hover:text-slate-200"
        >
          <FlaskConical className="h-3.5 w-3.5 text-violet-400" />
          Test Scenarios (Offline Simulator)
          {expanded ? (
            <ChevronUp className="h-3.5 w-3.5" />
          ) : (
            <ChevronDown className="h-3.5 w-3.5" />
          )}
        </button>

        {activeScenario && (
          <button
            type="button"
            onClick={() => onSelectScenario(null)}
            className="inline-flex items-center gap-1 rounded-md border border-slate-700 bg-slate-900 px-2 py-0.5 text-[10px] font-medium text-slate-300 transition hover:border-slate-600 hover:text-white"
          >
            <RotateCcw className="h-2.5 w-2.5" />
            Exit Sim
          </button>
        )}
      </div>

      {expanded && (
        <div className="mt-2 grid grid-cols-2 gap-1.5 border-t border-slate-800/80 pt-2">
          {SIMULATOR_SCENARIOS.map((sc) => {
            const selected = activeScenario === sc.id;
            return (
              <button
                key={sc.id}
                type="button"
                onClick={() => onSelectScenario(selected ? null : sc.id)}
                title={sc.hint}
                className={`rounded-lg border px-2.5 py-1.5 text-left transition ${
                  selected
                    ? "border-violet-500/50 bg-violet-500/15 text-violet-200"
                    : "border-slate-800 bg-[#0b0e14] text-slate-300 hover:border-slate-700 hover:text-slate-100"
                }`}
              >
                <div className="text-[11px] font-medium">{sc.label}</div>
                <div className="truncate text-[10px] text-slate-500">{sc.hint}</div>
              </button>
            );
          })}
        </div>
      )}
    </footer>
  );
}
