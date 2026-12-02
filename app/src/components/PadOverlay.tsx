import { useEffect, useRef, useState, useSyncExternalStore, type ReactNode } from "react";
import { comboName, comboOf, type ControllerPrefs, type Kind } from "../controller";
import { layer, padState, watchPad } from "../padNav";
import { Combo, Glyph } from "./Glyph";

/** The gold corners that mark what the controller is on, gliding from one control to the next and staying with it while
 *  a map or page moves. */
function Ring() {
  const ring = useRef<HTMLDivElement>(null);
  useEffect(() => {
    let frame = 0,
      last: Element | null = null,
      until = 0;
    const follow = (now: number) => {
      frame = requestAnimationFrame(follow);
      const box = ring.current;
      if (!box) return;
      const el = document.activeElement;
      if (!el || el === document.body) {
        box.style.opacity = "0";
        last = null;
        return;
      }
      // A tile is marked round its picture, not its name too.
      const mark = el.querySelector(":scope > .frame, :scope > .chev") ?? el;
      const r = mark.getBoundingClientRect();
      if (mark !== last) {
        until = last ? now + 130 : 0;
        last = mark;
        box.style.borderRadius = getComputedStyle(mark).borderRadius;
      }
      const pad = 5;
      box.classList.toggle("glide", now < until);
      box.style.opacity = "1";
      box.style.transform = `translate(${r.left - pad}px, ${r.top - pad}px)`;
      box.style.width = `${r.width + pad * 2}px`;
      box.style.height = `${r.height + pad * 2}px`;
    };
    frame = requestAnimationFrame(follow);
    return () => cancelAnimationFrame(frame);
  }, []);
  return (
    <div ref={ring} className="pad-ring" aria-hidden>
      <i />
      <i />
      <i />
      <i />
    </div>
  );
}

/** What the screen on show offers, for the strip of hints. */
function useScreen() {
  const [screen, setScreen] = useState({ map: false, tabs: false });
  useEffect(() => {
    const look = () => {
      const top = layer();
      const next = { map: !!top.querySelector(".pz"), tabs: !!top.querySelector('[role="tablist"], .era-tabs, .floor-tabs, .seg') };
      setScreen((was) => (was.map === next.map && was.tabs === next.tabs ? was : next));
    };
    look();
    const timer = setInterval(look, 250);
    return () => clearInterval(timer);
  }, []);
  return screen;
}

function Hint({ bits, kind, children }: { bits: number[]; kind: Kind; children: ReactNode }) {
  return (
    <span className="pad-hint">
      {bits.map((b) => (
        <Glyph key={b} bit={b} kind={kind} />
      ))}
      {children}
    </span>
  );
}

function Hints({ kind, combo, stay }: { kind: Kind; combo: number; stay: boolean }) {
  const screen = useScreen();
  const nintendo = kind === "nintendo";
  return (
    <div className="pad-hints" aria-hidden>
      <Hint bits={[nintendo ? 0x2000 : 0x1000]} kind={kind}>
        Select
      </Hint>
      <Hint bits={[nintendo ? 0x1000 : 0x2000]} kind={kind}>
        Back
      </Hint>
      {screen.tabs && (
        <Hint bits={[0x0100, 0x0200]} kind={kind}>
          Switch
        </Hint>
      )}
      <span className="pad-hint">
        <b className="glyph g-stick">R</b>
        {screen.map ? "Map" : "Scroll"}
      </span>
      {screen.map && (
        <Hint bits={[0x10000, 0x20000]} kind={kind}>
          Zoom
        </Hint>
      )}
      <span className="pad-hint pad-hint-end">
        <Combo mask={combo} kind={kind} />
        {stay ? "Play" : "Hide"}
      </span>
    </div>
  );
}

/** Everything drawn over the app while a controller is in use. */
export function PadOverlay({ prefs }: { prefs: ControllerPrefs }) {
  const pad = useSyncExternalStore(watchPad, padState);
  const kind: Kind = pad.nintendo ? "nintendo" : "xbox";
  const combo = comboOf(prefs, kind);
  if (pad.released)
    return (
      <div className="pad-released" role="status">
        <b>Playing</b>
        <Combo mask={combo} kind={kind} />
        <span className="sr-only">{comboName(combo, kind)}</span>
        <span>to use the journal</span>
      </div>
    );
  if (!pad.using) return null;
  return (
    <>
      <Ring />
      {pad.cursor && <div className="pad-cursor" style={{ transform: `translate(${pad.cursor.x}px, ${pad.cursor.y}px)` }} aria-hidden />}
      <Hints kind={kind} combo={combo} stay={prefs.stay} />
    </>
  );
}
