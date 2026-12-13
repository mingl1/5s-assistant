import { useEffect, useState } from "react";
import { ConnectionBar } from "./components/ConnectionBar";
import { EnemyRoster } from "./components/EnemyRoster";
import { PasteIgnPanel } from "./components/PasteIgnPanel";
import { SettingsModal } from "./components/SettingsModal";
import { SimulatorBar } from "./components/SimulatorBar";
import {
  getState,
  openMultiOpgg,
  openUrl,
  refreshNow,
  setSimulation,
  subscribeState,
  updateSettings,
} from "./lib/tauri";
import { INITIAL_SNAPSHOT, type AppSettings, type AppSnapshot } from "./types";

export function App() {
  const [snapshot, setSnapshot] = useState<AppSnapshot>(INITIAL_SNAPSHOT);
  const [refreshing, setRefreshing] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [toast, setToast] = useState<string | null>(null);

  const showToast = (msg: string) => {
    setToast(msg);
    setTimeout(() => {
      setToast((prev) => (prev === msg ? null : prev));
    }, 2400);
  };

  useEffect(() => {
    let unlisten: (() => void) | undefined;

    getState()
      .then(setSnapshot)
      .catch(() => {});

    subscribeState((next) => {
      setSnapshot(next);
    })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});

    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const handleSaveSettings = async (nextSettings: AppSettings) => {
    try {
      const updated = await updateSettings(nextSettings);
      setSnapshot(updated);
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleRefresh = async () => {
    setRefreshing(true);
    try {
      const updated = await refreshNow();
      setSnapshot(updated);
    } catch (err) {
      showToast(String(err));
    } finally {
      setRefreshing(false);
    }
  };

  const handleOpenMulti = async () => {
    try {
      await openMultiOpgg();
      showToast("Opened enemy Multi-OP.GG in browser.");
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleOpenSingle = async (url: string) => {
    try {
      await openUrl(url);
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleCopyUrl = async (url: string) => {
    try {
      await navigator.clipboard.writeText(url);
      showToast("Multi-OP.GG URL copied to clipboard.");
    } catch {
      showToast("Clipboard copy unavailable.");
    }
  };

  const handleSelectScenario = async (scenario: string | null) => {
    try {
      const updated = await setSimulation(scenario);
      setSnapshot(updated);
      if (scenario) {
        showToast(`Loaded simulation: ${scenario}`);
      } else {
        showToast("Exited simulator — watching League Client.");
      }
    } catch (err) {
      showToast(String(err));
    }
  };

  return (
    <div className="mx-auto flex min-h-full max-w-xl flex-col gap-3 p-3.5">
      <ConnectionBar
        snapshot={snapshot}
        refreshing={refreshing}
        onToggleAutoOpen={(autoOpen) =>
          handleSaveSettings({ ...snapshot.settings, autoOpen })
        }
        onChangeRegion={(regionOverride) =>
          handleSaveSettings({ ...snapshot.settings, regionOverride })
        }
        onRefresh={handleRefresh}
        onOpenSettings={() => setSettingsOpen(true)}
      />

      <main className="flex flex-1 flex-col gap-3">
        <EnemyRoster
          snapshot={snapshot}
          onOpenMulti={handleOpenMulti}
          onOpenSingle={handleOpenSingle}
          onCopyUrl={handleCopyUrl}
        />

        <PasteIgnPanel
          activeRegion={snapshot.connection.activeRegion}
          onOpenUrl={handleOpenSingle}
          onCopyUrl={handleCopyUrl}
        />
      </main>

      <SimulatorBar
        activeScenario={snapshot.simulatorScenario}
        onSelectScenario={handleSelectScenario}
      />

      {settingsOpen && (
        <SettingsModal
          settings={snapshot.settings}
          lockfileSource={snapshot.connection.lockfileSource}
          onSave={handleSaveSettings}
          onClose={() => setSettingsOpen(false)}
        />
      )}

      {toast && (
        <div className="fixed bottom-4 left-1/2 z-50 -translate-x-1/2 rounded-lg border border-slate-700 bg-slate-900/95 px-3 py-1.5 text-xs font-medium text-slate-100 shadow-lg">
          {toast}
        </div>
      )}
    </div>
  );
}

export default App;
