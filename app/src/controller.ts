import { useEffect, useState } from "react";
import { invoke, isRemote, listen } from "./ipc";
import { useLocal } from "./store";
import { act, pointerUsed, setControl, type Control, type PadAction } from "./padNav";

/** The controller's settings and names. The app's backend reads the controller and sends what was pressed; padNav.ts
 *  turns that into moving around the app. */

export type Kind = "xbox" | "nintendo";
export type Device = { id: string; name: string; kind: Kind; ready: boolean; held: number };
export type ControllerStatus = { devices: Device[]; active: string | null; others: string[] };

/** Each button's bit (see controller.rs) and what is printed on it, in the order a combo is read out. The face buttons
 *  go by where they are. */
export const BUTTONS: [number, string, string][] = [
  [0x0020, "View", "Minus"],
  [0x0010, "Menu", "Plus"],
  [0x0400, "Home", "Home"],
  [0x0800, "Capture", "Capture"],
  [0x0100, "LB", "L"],
  [0x0200, "RB", "R"],
  [0x10000, "LT", "ZL"],
  [0x20000, "RT", "ZR"],
  [0x0001, "D-pad up", "D-pad up"],
  [0x0002, "D-pad down", "D-pad down"],
  [0x0004, "D-pad left", "D-pad left"],
  [0x0008, "D-pad right", "D-pad right"],
  [0x1000, "A", "B"],
  [0x2000, "B", "A"],
  [0x4000, "X", "Y"],
  [0x8000, "Y", "X"],
  [0x0040, "left stick click", "left stick click"],
  [0x0080, "right stick click", "right stick click"],
];

export const buttonName = (bit: number, kind: Kind): string => {
  const b = BUTTONS.find((x) => x[0] === bit);
  return b ? b[kind === "nintendo" ? 2 : 1] : "";
};

/** The bits of a combo, in reading order. */
export const buttonsIn = (mask: number): number[] => BUTTONS.filter(([bit]) => mask & bit).map(([bit]) => bit);

export const comboName = (mask: number, kind: Kind): string =>
  buttonsIn(mask)
    .map((bit) => buttonName(bit, kind))
    .join(" + ");

/** The button printed X and a left stick click: X is at the top of a Nintendo controller, on the left of an Xbox one. */
export const defaultCombo = (kind: Kind): number => 0x0040 | (kind === "nintendo" ? 0x8000 : 0x4000);

export type ControllerPrefs = {
  on: boolean;
  /** The player's own open-and-close buttons, or 0 for the default. */
  combo: number;
  /** Closing hands the controller back to the game and leaves the app on screen. */
  stay: boolean;
  /** The controller to listen to, or null for whichever is being used. */
  device: string | null;
};
export const CONTROLLER_DEFAULTS: ControllerPrefs = { on: false, combo: 0, stay: false, device: null };

export const comboOf = (prefs: ControllerPrefs, kind: Kind): number => prefs.combo || defaultCombo(kind);

/** Keeps the backend told of the player's choices and does what the controller asks. Returns the settings, and whether
 *  this system can use a controller at all. Only the app's own window: a second screen has no say. */
export function useController() {
  const [saved, save] = useLocal<Partial<ControllerPrefs>>("controller", {});
  const prefs: ControllerPrefs = { ...CONTROLLER_DEFAULTS, ...saved };
  const [supported, setSupported] = useState(false);
  useEffect(() => {
    if (isRemote) return;
    invoke<boolean>("set_controller", { enabled: prefs.on, combo: prefs.combo, stay: prefs.stay, choice: prefs.device })
      .then(setSupported)
      .catch(() => setSupported(false));
  }, [prefs.on, prefs.combo, prefs.stay, prefs.device]);
  useEffect(() => {
    if (isRemote || !prefs.on) return;
    const offs: (() => void)[] = [];
    let gone = false;
    const keep = (f: () => void) => (gone ? f() : offs.push(f));
    void listen<PadAction>("controller", (e) => act(e.payload)).then(keep);
    void listen<Control>("controller-state", (e) => setControl(e.payload)).then(keep);
    window.addEventListener("pointerdown", pointerUsed);
    return () => {
      gone = true;
      offs.forEach((f) => f());
      window.removeEventListener("pointerdown", pointerUsed);
      pointerUsed();
    };
  }, [prefs.on]);
  return { prefs, set: save, supported };
}
