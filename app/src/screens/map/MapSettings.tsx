import { useState } from "react";
import { Sheet, Toggle } from "../../components/chrome";
import { Prefs } from "./prefs";

export function Settings({ prefs, setPrefs, onClose }: { prefs: Prefs; setPrefs: (p: Prefs) => void; onClose: () => void }) {
  return (
    <Sheet title="Map settings" onClose={onClose}>
      <div className="setting">
        <span>Use the game's own map pictures</span>
        <Toggle on={prefs.gamePictures} label="game map pictures" onChange={(v) => setPrefs({ ...prefs, gamePictures: v })} />
      </div>
      <div className="setting">
        <span>Follow Link to each new area</span>
        <Toggle on={prefs.follow} label="follow Link" onChange={(v) => setPrefs({ ...prefs, follow: v })} />
      </div>
      <div className="setting">
        <span>Display contents of treasure chests</span>
        <Toggle on={prefs.contents} label="chest contents" onChange={(v) => setPrefs({ ...prefs, contents: v })} />
      </div>
      <div className="setting">
        <span>Display Link on the map</span>
        <Toggle on={prefs.showLink} label="Link" onChange={(v) => setPrefs({ ...prefs, showLink: v })} />
      </div>
      <div className="setting">
        <span>Reveal the Lost Woods maze as I explore it</span>
        <Toggle on={prefs.reveal} label="reveal the Lost Woods maze as I explore" onChange={(v) => setPrefs({ ...prefs, reveal: v })} />
      </div>
      <p className="note">
        The map pictures, place names' positions and floors are read from your own Longshot game files and kept only on this PC; the app ships none of them.
        Positions come from the game's placement data. Drag to move, scroll or pinch to zoom.
      </p>
    </Sheet>
  );
}

/** The button that keeps a spoiler hidden until it is asked for. */
export function Spoiler({ hints }: { hints: { title: string; text: string }[] }) {
  const [open, setOpen] = useState(false);
  return (
    <div className="spoil">
      <h3>Spoiler</h3>
      {!open ? (
        <>
          <p className="small muted" style={{ textAlign: "center", margin: 0 }}>
            How to find it. Hidden until you ask.
          </p>
          <button className="spoil-btn" onClick={() => setOpen(true)}>
            Show me how to get it
          </button>
        </>
      ) : hints.length ? (
        <>
          {hints.map((h) => (
            <p key={h.title} className="hint">
              <b>{h.title}.</b> {h.text}
            </p>
          ))}
          <p className="src">Where it is and what the game calls it come from your own game files. Anything about how to get there is a tip written by hand.</p>
          <button className="spoil-btn" onClick={() => setOpen(false)}>
            Hide it again
          </button>
        </>
      ) : (
        <p className="small muted" style={{ textAlign: "center" }}>
          Nothing more is known about this one yet.
        </p>
      )}
    </div>
  );
}
