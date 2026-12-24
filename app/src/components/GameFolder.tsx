import { useEffect, useState } from "react";
import { invoke } from "../ipc";
import type { LiveState } from "../model";
import { SettingRow } from "./chrome";
import { FolderGuide, type GuideLine } from "./FolderGuide";

const LOOKS_LIKE: GuideLine[] = [
  { depth: 0, name: "Longshot", note: "a folder above the game works too" },
  { depth: 1, name: "\u2026", note: "older: stable \u203a v3.2.0 \u00b7 newer launcher: data \u203a versions \u203a \u2026 \u203a builds" },
  { depth: 2, name: "v3.2.0 or default", pick: true },
  { depth: 3, name: "longshot.exe", file: true },
  { depth: 3, name: "romfs", note: "newer builds have data \u203a longshot_romfs.idx instead" },
];

function LauncherAppImage() {
  const [path, setPath] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let mounted = true;
    invoke<string | null>("get_linux_launcher")
      .then((path) => mounted && setPath(path))
      .catch((e) => mounted && setError(String(e)));
    return () => {
      mounted = false;
    };
  }, []);
  const choose = (clear: boolean) => {
    setBusy(true);
    setError(null);
    invoke<string | null>("choose_linux_launcher", { clear })
      .then(setPath)
      .catch((e) => setError(String(e)))
      .finally(() => setBusy(false));
  };
  return (
    <SettingRow
      label="Longshot Launcher AppImage"
      hint="Choose the launcher you normally use. Start game once uses it for newer builds and follows the launcher's save settings."
      stack
    >
      {path && <code className="set-path selectable">{path}</code>}
      <div className="set-btns">
        <button className="set-btn ghost" disabled={busy} onClick={() => choose(false)}>
          {path ? "Change AppImage…" : "Choose AppImage…"}
        </button>
        {path && (
          <button className="set-btn ghost" disabled={busy} onClick={() => choose(true)}>
            Clear choice
          </button>
        )}
      </div>
      {error && (
        <p className="set-error" role="alert">
          {error}
        </p>
      )}
    </SettingRow>
  );
}

/** Lets the player point the app at their game when the automatic search misses it. The app only reads the folder. */
export function GameFolder({ s }: { s: LiveState }) {
  const [path, setPath] = useState("");
  const [error, setError] = useState<string | null>(null);
  const apply = (value: string) => {
    setError(null);
    invoke("set_game_dir", { path: value })
      .then(() => setPath(""))
      .catch((e) => setError(String(e)));
  };
  const browse = () =>
    invoke<string | null>("pick_folder", { game: true })
      .then((picked) => picked && apply(picked))
      .catch((e) => setError(String(e)));
  return (
    <>
      <SettingRow label="In use" stack>
        {s.game_folder ? (
          <div className="set-path-line">
            <span className={`set-tag ${s.game_folder_chosen ? "on" : ""}`}>{s.game_folder_chosen ? "Your choice" : "Found automatically"}</span>
            <code className="set-path selectable">{s.game_folder}</code>
            <span className="set-ok">✓ Game files found here{s.version ? `: ${s.version}` : ""}</span>
          </div>
        ) : (
          <span className="set-muted">No game found yet.</span>
        )}
      </SettingRow>
      <SettingRow label="Use another folder" hint="Only needed for a portable launcher or a game kept somewhere else. The app only reads it." stack>
        <FolderGuide
          title="The right game folder looks like this"
          lines={LOOKS_LIKE}
          foot="It is the folder with longshot.exe in it. Not your .nup, and not the save folder."
        />
        <div className="set-field">
          <input
            type="text"
            className="set-input"
            value={path}
            spellCheck={false}
            placeholder="Folder path"
            aria-label="Game folder path"
            onChange={(e) => setPath(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && path.trim() && apply(path)}
          />
          <div className="set-btns">
            <button className="set-btn ghost" onClick={browse}>
              Browse…
            </button>
            <button className="set-btn" disabled={!path.trim()} onClick={() => apply(path)}>
              Use
            </button>
          </div>
        </div>
        {s.game_folder_chosen && (
          <button className="set-btn ghost set-btn-start" onClick={() => apply("")}>
            Go back to automatic
          </button>
        )}
        {error && (
          <p className="set-error" role="alert">
            {error}
          </p>
        )}
      </SettingRow>
      {s.bridge_config_supported === false && <LauncherAppImage />}
    </>
  );
}
