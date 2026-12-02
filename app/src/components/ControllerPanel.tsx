import { useEffect, useState, type ReactNode } from "react";
import { comboName, comboOf, type ControllerStatus, type Device, type Kind, type useController } from "../controller";
import { invoke, listen } from "../ipc";
import { SettingRow, Toggle } from "./chrome";
import { Combo, Glyph } from "./Glyph";
import { Pad } from "./icons";

type Props = ReturnType<typeof useController>;

/** The connected controllers and what is held on them, asked for while the settings are open. */
function useStatus(on: boolean) {
  const [status, setStatus] = useState<ControllerStatus>({ devices: [], active: null, others: [] });
  const [seen, setSeen] = useState<Kind>("xbox");
  useEffect(() => {
    if (!on) return;
    const ask = () =>
      invoke<ControllerStatus>("controller_status")
        .then((s) => {
          setStatus(s);
          const used = s.devices.find((d) => d.id === s.active);
          if (used) setSeen(used.kind);
        })
        .catch(() => {});
    void ask();
    const timer = setInterval(ask, 120);
    return () => clearInterval(timer);
  }, [on]);
  return { status, kind: seen };
}

/** One choice in a list of them: a card with a round mark. */
function Choice({ on, title, note, onPick, children }: { on: boolean; title: string; note: ReactNode; onPick: () => void; children?: ReactNode }) {
  return (
    <button className={`pad-choice ${on ? "on" : ""}`} role="radio" aria-checked={on} onClick={onPick}>
      <i className="mark" aria-hidden />
      <span className="what">
        <b>{title}</b>
        <small>{note}</small>
      </span>
      {children}
    </button>
  );
}

/** Which controller to listen to. */
function Controllers({ prefs, set, status }: Pick<Props, "prefs" | "set"> & { status: ControllerStatus }) {
  const pick = (device: string | null) => set({ ...prefs, device });
  const note = (d: Device) => (!d.ready ? "Found. Press a button on it." : d.held ? "Pressing…" : d.id === status.active ? "In use" : "Connected");
  const missing = prefs.device && !status.devices.some((d) => d.id === prefs.device);
  return (
    <SettingRow label="Your controllers" hint="Press a button on one to see it light up." stack>
      <div className="pad-choices" role="radiogroup" aria-label="Controller to use">
        <Choice on={!prefs.device} title="Automatic" note="Whichever you are pressing" onPick={() => pick(null)} />
        {status.devices.map((d) => (
          <Choice key={d.id} on={prefs.device === d.id} title={d.name} note={note(d)} onPick={() => pick(d.id)}>
            <span className={`pad-lamp ${d.held ? "press" : d.ready ? "ready" : ""}`}>
              <Pad />
            </span>
          </Choice>
        ))}
        {missing && <Choice on title="Your chosen controller" note="Not connected. Pick another, or Automatic." onPick={() => {}} />}
      </div>
      {status.devices.length === 0 && (
        <p className="set-note">
          No controller found. Connect it by cable or pair it in Windows' Bluetooth settings (on a Pro Controller, hold the small button beside the USB port),
          then press a button.
        </p>
      )}
      {status.others.length > 0 && (
        <p className="set-muted">Also seen, but not readable by the app: {status.others.join(", ")}. Xbox-style and Switch Pro controllers work.</p>
      )}
    </SettingRow>
  );
}

/** The buttons as they sit on a controller (shoulders, then the middle of the pad, then sticks), lighting while held. */
const SIDES = {
  left: { top: [0x10000, 0x0100], cross: [0x0001, 0x0004, 0x0008, 0x0002], stick: 0x0040 },
  right: { top: [0x20000, 0x0200], cross: [0x8000, 0x4000, 0x2000, 0x1000], stick: 0x0080 },
};

function Test({ held, kind }: { held: number; kind: Kind }) {
  const glyph = (bit: number) => <Glyph key={bit} bit={bit} kind={kind} lit={!!(held & bit)} />;
  const side = (name: keyof typeof SIDES) => (
    <div className={`pad-side pad-side-${name}`}>
      <div>{SIDES[name].top.map(glyph)}</div>
      {/* (up, left, right and down, set out as a cross) */}
      <div className="pad-cross">{SIDES[name].cross.map(glyph)}</div>
      <div>{glyph(SIDES[name].stick)}</div>
    </div>
  );
  // (Xbox controllers have no Capture button, and keep Home to the system)
  const middle = kind === "nintendo" ? [0x0020, 0x0010, 0x0800, 0x0400] : [0x0020, 0x0010];
  return (
    <SettingRow label="Button test" hint={held ? comboName(held, kind) : "Nothing held."} stack>
      <div className="pad-test">
        {side("left")}
        <div className="pad-middle">{middle.map(glyph)}</div>
        {side("right")}
      </div>
    </SettingRow>
  );
}

/** The buttons that open and close the app, and recording new ones. */
function Hotkey({ prefs, set, kind }: Pick<Props, "prefs" | "set"> & { kind: Kind }) {
  const [recording, setRecording] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  useEffect(() => {
    if (!recording) return;
    let off: (() => void) | undefined,
      gone = false;
    listen<{ buttons: number; ok: boolean }>("controller-recorded", ({ payload }) => {
      setRecording(false);
      if (payload.ok) set({ ...prefs, combo: payload.buttons });
      else
        setProblem(
          payload.buttons ? `${comboName(payload.buttons, kind)} on its own would fire all the time. Use two or more buttons.` : "No buttons were pressed.",
        );
    }).then((f) => {
      if (gone) return f();
      off = f;
      void invoke("record_combo", { on: true });
    });
    return () => {
      gone = true;
      off?.();
      void invoke("record_combo", { on: false });
    };
    // Only starting and stopping a recording matters here.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [recording]);
  const combo = comboOf(prefs, kind);
  return (
    <SettingRow label="Open and close button" hint="Two or more buttons held together, or Home or Capture on its own." stack>
      <div className={`pad-hotkey ${recording ? "recording" : ""}`}>
        <div role="status">
          {recording ? (
            <b>Hold your buttons, then let go…</b>
          ) : (
            <>
              <Combo mask={combo} kind={kind} />
              <small>{comboName(combo, kind)}</small>
            </>
          )}
        </div>
        <div className="set-btns">
          <button
            className="set-btn"
            onClick={() => {
              setProblem(null);
              setRecording(!recording);
            }}
          >
            {recording ? "Cancel" : "Change"}
          </button>
          {!recording && prefs.combo !== 0 && (
            <button className="set-btn ghost" onClick={() => set({ ...prefs, combo: 0 })}>
              Default
            </button>
          )}
        </div>
      </div>
      {problem && (
        <p className="set-error" role="alert">
          {problem}
        </p>
      )}
    </SettingRow>
  );
}

/** The controller settings, on the Settings page. */
export function ControllerPanel({ prefs, set }: Props) {
  const { status, kind } = useStatus(prefs.on);
  const nintendo = kind === "nintendo";
  const used = status.devices.find((d) => d.id === status.active);
  const guide: [number[], string][] = [
    [[0x0001, 0x0002, 0x0004, 0x0008], "Jump between buttons (the left stick does too)"],
    [[0x0040], "On maps, the left stick is a pointer that reaches every marker"],
    [[nintendo ? 0x2000 : 0x1000], "Select"],
    [[nintendo ? 0x1000 : 0x2000], "Close a card, or go back"],
    [[0x0100, 0x0200], "Previous or next tab, age or floor"],
    [[0x0080], "The right stick moves a map or scrolls a page"],
    [[0x10000, 0x20000], "Zoom a map out or in"],
  ];
  return (
    <>
      <SettingRow label="Control with a controller" hint="Press your buttons while playing to use the journal, and again to get back to the game.">
        <Toggle on={prefs.on} label="Control with a controller" onChange={(on) => set({ ...prefs, on })} />
      </SettingRow>
      {prefs.on && (
        <>
          <Controllers prefs={prefs} set={set} status={status} />
          <Test held={used?.held ?? 0} kind={kind} />
          <Hotkey prefs={prefs} set={set} kind={kind} />
          <SettingRow label="Pressing it again" stack>
            <div className="pad-choices" role="radiogroup" aria-label="What pressing it again does">
              <Choice on={!prefs.stay} title="Hide the journal" note="It is minimised and the game is back." onPick={() => set({ ...prefs, stay: false })} />
              <Choice
                on={prefs.stay}
                title="Keep it on screen"
                note="It stays on top of the game, and your controller goes back to playing."
                onPick={() => set({ ...prefs, stay: true })}
              />
            </div>
          </SettingRow>
          <details className="set-details">
            <summary>What the buttons do</summary>
            <ul className="pad-guide">
              {guide.map(([bits, text]) => (
                <li key={text}>
                  <span>
                    {bits.map((b) => (
                      <Glyph key={b} bit={b} kind={kind} />
                    ))}
                  </span>
                  {text}
                </li>
              ))}
            </ul>
          </details>
          <p className="set-about">The app only reads your controller, so the game still receives what you press. Play in borderless or windowed mode.</p>
        </>
      )}
    </>
  );
}
