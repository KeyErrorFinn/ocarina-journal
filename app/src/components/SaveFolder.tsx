import { useState } from "react";
import { invoke } from "../ipc";
import type { LiveState } from "../model";
import { SettingRow } from "./chrome";
import { FolderGuide, type GuideLine } from "./FolderGuide";

const LOOKS_LIKE: GuideLine[] = [
  { depth: 0, name: "save", note: "not save-work; a folder above works too" },
  { depth: 1, name: "a long name of letters and numbers", pick: true },
  { depth: 2, name: "slot_00", note: "with progress.sav inside" },
  { depth: 2, name: "slot_01", note: "one for each save file" },
  { depth: 2, name: "account.sav", file: true },
];

/** Lets the player point the app at their saves when the automatic search misses them. The app only reads the folder. */
export function SaveFolder({ s }: { s: LiveState }) {
  const [path, setPath] = useState("");
  const [error, setError] = useState<string | null>(null);
  const apply = (value: string) => {
    setError(null);
    invoke("set_save_dir", { path: value })
      .then(() => setPath(""))
      .catch((e) => setError(String(e)));
  };
  const browse = () =>
    invoke<string | null>("pick_folder")
      .then((picked) => picked && apply(picked))
      .catch((e) => setError(String(e)));
  return (
    <>
      <SettingRow label="In use" stack>
        {s.save_dir ? (
          <div className="set-path-line">
            <span className={`set-tag ${s.save_dir_chosen ? "on" : ""}`}>{s.save_dir_chosen ? "Your choice" : "Found automatically"}</span>
            <code className="set-path selectable">{s.save_dir}</code>
            <span className={s.saves.length ? "set-ok" : "set-error"}>
              {s.saves.length
                ? `✓ ${s.saves.length} save ${s.saves.length === 1 ? "file" : "files"} here: ${s.saves
                    .map((x) => x.slot)
                    .sort()
                    .join(", ")}`
                : "No save could be read here."}
            </span>
          </div>
        ) : (
          <span className="set-muted">No saves found yet.</span>
        )}
      </SettingRow>
      <SettingRow label="Use another folder" hint="Only needed if your saves aren't found, or the wrong ones are. The app only reads them." stack>
        <FolderGuide
          title="The right save folder looks like this"
          lines={LOOKS_LIKE}
          foot={
            s.bridge_config_supported === false
              ? "Look in ~/.local/share/longshot (profiles, then your profile, saves, save), or in user/save inside your game folder."
              : "Newer launcher: paste %LOCALAPPDATA%\\Longshot\\data\\profiles into the folder window's address bar, then open your profile, saves, save. Older: %APPDATA%\\Longshot\\save, or user\\save inside your game folder."
          }
        />
        <div className="set-field">
          <input
            type="text"
            className="set-input"
            value={path}
            spellCheck={false}
            placeholder="Folder path"
            aria-label="Save folder path"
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
        {s.save_dir_chosen && (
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
    </>
  );
}
