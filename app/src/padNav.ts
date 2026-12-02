/** Moving around the app with a controller: the D-pad jumps between buttons, on maps the left stick is a free pointer
 *  that reaches every marker, and the right stick moves a map or scrolls a page. */

export type Dir = "up" | "down" | "left" | "right";
export type PadAction =
  | { kind: "take" }
  | { kind: "move"; dir: Dir; stick: boolean }
  | { kind: "stick"; x: number; y: number }
  | { kind: "select" }
  | { kind: "back" }
  | { kind: "switch"; step: number }
  | { kind: "map"; x: number; y: number; zoom: number };
export type Control = { controlling: boolean; stay: boolean; nintendo: boolean };

/** Fired on the map picture's element to move it, or to zoom it about `at` (its middle otherwise). */
export const PAD_MAP = "oj-pad-map";
export type MapSteer = { x: number; y: number; zoom: number; at?: { x: number; y: number } };

export type PadState = {
  /** The controller is what is being used (until the mouse is). */
  using: boolean;
  /** The map pointer, in window pixels, while the left stick is steering it. */
  cursor: { x: number; y: number } | null;
  /** The game has the controller and the app is still on screen. */
  released: boolean;
  nintendo: boolean;
};

let state: PadState = { using: false, cursor: null, released: false, nintendo: false };
const watchers = new Set<() => void>();
export const padState = () => state;
export function watchPad(f: () => void) {
  watchers.add(f);
  return () => void watchers.delete(f);
}
function change(next: Partial<PadState>) {
  state = { ...state, ...next };
  if (typeof document !== "undefined") document.documentElement.toggleAttribute("data-pad", state.using);
  watchers.forEach((f) => f());
}

export function pointerUsed() {
  if (state.using || state.cursor) change({ using: false, cursor: null });
}

let controlled = false;
export function setControl(c: Control) {
  const gave = controlled && !c.controlling;
  controlled = c.controlling;
  if (c.controlling) change({ released: false, nintendo: c.nintendo });
  else if (gave && c.stay) {
    (document.activeElement as HTMLElement | null)?.blur();
    change({ released: true, using: false, cursor: null, nintendo: c.nintendo });
  } else change({ released: state.released && c.stay, nintendo: c.nintendo });
}

export type Box = { left: number; top: number; right: number; bottom: number };

/** Which box lies best in a direction from `from`: first those straight that way (overlapping it side to side), the
 *  closest of them; otherwise a close one off to the side. -1 when nothing lies that way. */
export function nearest(from: Box, boxes: Box[], dir: Dir): number {
  const sideways = dir === "left" || dir === "right";
  const sign = dir === "left" || dir === "up" ? -1 : 1;
  // A box as [start, end] along the direction (growing the way pressed) and [start, end] across it.
  const spans = (b: Box) => {
    const [a0, a1, c0, c1] = sideways ? [b.left, b.right, b.top, b.bottom] : [b.top, b.bottom, b.left, b.right];
    return sign > 0 ? { a0, a1, c0, c1 } : { a0: -a1, a1: -a0, c0, c1 };
  };
  const f = spans(from);
  const middle = (f.c0 + f.c1) / 2;
  let best = -1,
    score = Infinity;
  boxes.forEach((b, i) => {
    const s = spans(b);
    const along = (s.a0 + s.a1 - f.a0 - f.a1) / 2;
    if (along <= 1) return;
    const gap = Math.max(0, s.a0 - f.a1);
    const apart = Math.max(0, f.c0 - s.c1, s.c0 - f.c1);
    // How far off to the side: none when the middle of where we are falls within it, so a wide button below counts as
    // straight below.
    const off = Math.max(0, s.c0 - middle, middle - s.c1);
    const n = apart === 0 && Math.min(f.c1, s.c1) > Math.max(f.c0, s.c0) ? gap + along * 0.3 + off * 0.5 : 40 + along + apart * 3 + off * 0.5;
    if (n < score) {
      best = i;
      score = n;
    }
  });
  return best;
}

const CONTROLS = 'button:not([disabled]), a[href], input:not([disabled]), select, textarea, summary, [tabindex]:not([tabindex="-1"])';

/** What the controller moves within: the sheet or prompt on top if there is one, else the whole screen. */
export function layer(): Document | Element {
  const open = document.querySelectorAll('[role="dialog"], [role="alertdialog"]');
  return open[open.length - 1] ?? document;
}

const inWindow = (r: Box) => r.right > 0 && r.bottom > 0 && r.left < innerWidth && r.top < innerHeight;

function scroller(el: Element | null): HTMLElement | null {
  for (let p = el?.parentElement ?? null; p; p = p.parentElement) {
    const s = getComputedStyle(p);
    if (/auto|scroll/.test(s.overflowY) && p.scrollHeight > p.clientHeight + 1) return p;
    if (/auto|scroll/.test(s.overflowX) && p.scrollWidth > p.clientWidth + 1) return p;
  }
  return null;
}

/** Whether the controller can go to this control: it is on screen, or can be scrolled to. On a map only what shows. */
export function usable(el: Element): boolean {
  const r = el.getBoundingClientRect();
  if (r.width < 2 || r.height < 2 || getComputedStyle(el).visibility === "hidden") return false;
  const map = el.closest(".pz");
  if (!map) return inWindow(r) || !!scroller(el);
  const m = map.getBoundingClientRect();
  const x = r.left + r.width / 2,
    y = r.top + r.height / 2;
  if (x < m.left || x > m.right || y < m.top || y > m.bottom || !inWindow(r)) return false;
  // (not hidden under a card or button lying over the map)
  const hit = document.elementFromPoint(x, y);
  return !hit || map.contains(hit);
}

export const controls = () => [...layer().querySelectorAll<HTMLElement>(CONTROLS)].filter(usable);

const focused = (): HTMLElement | null => {
  const el = document.activeElement as HTMLElement | null;
  return el && el !== document.body && layer().contains(el) && usable(el) ? el : null;
};

const nameOf = (el: Element) => el.getAttribute("aria-label") ?? el.textContent ?? "";
const screenName = () => (document.querySelector(".ttile") ? "home" : (document.querySelector(".phone h1, .phone .map-title")?.textContent ?? ""));
/** The control last used on each screen, to come back to it. */
const memory = new Map<string, string>();

function focusOn(el: HTMLElement) {
  el.focus({ preventScroll: true });
  // (a map is moved by its own code; scrolling it would shift the picture inside its frame)
  if (!el.closest(".pz")) el.scrollIntoView?.({ block: "nearest", inline: "nearest" });
  if (layer() === document) memory.set(screenName(), nameOf(el));
}

/** Somewhere sensible to start: where this screen was left, else its first tile or tab, else anything below the header. */
function start() {
  const all = controls().filter((e) => inWindow(e.getBoundingClientRect()));
  const left = layer() === document ? memory.get(screenName()) : undefined;
  const el =
    all.find((e) => left !== undefined && nameOf(e) === left) ??
    all.find((e) => e.matches(".ttile, [role=tab].on, .plaque")) ??
    all.find((e) => !e.closest("header, .map-top")) ??
    all[0];
  if (el) focusOn(el);
}

/** After a press the screen may have changed under the focus: once it has settled, put it somewhere. */
function settle() {
  for (const ms of [90, 450]) {
    setTimeout(() => {
      if (state.using && !state.cursor && !focused()) start();
    }, ms);
  }
}

/** A range slider steps with left and right (React notices the change only through the native setter). */
function slide(el: HTMLInputElement, step: number) {
  const before = el.value;
  if (step > 0) el.stepUp(5);
  else el.stepDown(5);
  const after = el.value;
  el.value = before;
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")?.set?.call(el, after);
  el.dispatchEvent(new Event("input", { bubbles: true }));
}

const theMap = () => layer().querySelector<HTMLElement>(".pz");
const steer = (map: Element, detail: MapSteer) => map.dispatchEvent(new CustomEvent(PAD_MAP, { detail }));

function move(dir: Dir) {
  change({ cursor: null });
  const now = focused();
  if (!now || !inWindow(now.getBoundingClientRect())) return start();
  if (now instanceof HTMLInputElement && now.type === "range" && (dir === "left" || dir === "right")) return slide(now, dir === "right" ? 1 : -1);
  const others = controls().filter((e) => e !== now);
  const i = nearest(
    now.getBoundingClientRect(),
    others.map((e) => e.getBoundingClientRect()),
    dir,
  );
  if (i >= 0) return focusOn(others[i]);
  // Nothing that way: bring more of the map or page into view.
  const map = theMap();
  if (map) steer(map, { x: dir === "right" ? 7 : dir === "left" ? -7 : 0, y: dir === "up" ? 7 : dir === "down" ? -7 : 0, zoom: 0 });
  else if (dir === "up" || dir === "down") scroller(now)?.scrollBy({ top: dir === "down" ? 160 : -160, behavior: "smooth" });
}

/** The left stick on a map: a pointer that snaps to what it is over, and drags the map along at its edges. */
function point(x: number, y: number) {
  const map = theMap();
  if (!map) return;
  const m = map.getBoundingClientRect();
  const from = state.cursor ?? { x: m.left + m.width / 2, y: m.top + m.height / 2 };
  const push = Math.min(1, Math.hypot(x, y));
  // (slow for a small push, so a marker is easy to land on)
  const speed = Math.min(innerWidth, innerHeight) * 0.02 * push;
  const at = {
    x: Math.min(m.right - 4, Math.max(m.left + 4, from.x + x * speed)),
    y: Math.min(m.bottom - 4, Math.max(m.top + 4, from.y - y * speed)),
  };
  const under = document.elementFromPoint(at.x, at.y);
  if (under && map.contains(under)) {
    const edge = 0.16;
    const outward = (pos: number, lo: number, size: number, way: number) => (pos < lo + size * edge && way < 0) || (pos > lo + size * (1 - edge) && way > 0);
    const px = outward(at.x, m.left, m.width, x) ? x * 0.8 : 0,
      py = outward(at.y, m.top, m.height, -y) ? y * 0.8 : 0;
    if (px || py) steer(map, { x: px, y: py, zoom: 0 });
  }
  change({ cursor: at });
  let target = under?.closest<HTMLElement>(CONTROLS) ?? null;
  if (!target) {
    let reach = 22;
    for (const el of controls()) {
      const r = el.getBoundingClientRect();
      const d = Math.hypot(Math.max(r.left - at.x, 0, at.x - r.right), Math.max(r.top - at.y, 0, at.y - r.bottom));
      if (d < reach) [target, reach] = [el, d];
    }
  }
  if (target) target.focus({ preventScroll: true });
  else (document.activeElement as HTMLElement | null)?.blur();
}

function select() {
  const el = focused();
  if (!el) {
    if (!state.cursor) start();
    return;
  }
  if (layer() === document) memory.set(screenName(), nameOf(el));
  el.click();
  settle();
}

function back() {
  const top = layer();
  const within = top === document ? document.querySelector(".phone") : (top as Element);
  // An open card or sheet closes first. (Not any "Close": the frameless window's own one quits the app.)
  const close = [...(within?.querySelectorAll<HTMLElement>('button.x[aria-label="Close"], .reveal-x') ?? [])].filter(usable).pop();
  const out = close ?? (top === document ? document.querySelector<HTMLElement>('.phone [aria-label="Back"], .phone [aria-label="Home"]') : null);
  out?.click();
  change({ cursor: null });
  settle();
}

/** The previous or next tab, age or floor on the screen. */
function turn(step: number) {
  const top = layer();
  // In this order: a screen's tabs, a map's ages, a dungeon's floors, then any other row of choices.
  const group = ['[role="tablist"]', ".era-tabs", ".floor-tabs", ".seg"].map((q) => top.querySelector(q)).find(Boolean);
  if (!group) return;
  const items = [...group.querySelectorAll<HTMLElement>("button")];
  const at = items.findIndex((b) => b.classList.contains("on"));
  items[(at + step + items.length) % items.length]?.click();
  settle();
}

/** The right stick and triggers: a map moves and zooms; anything else scrolls. */
function look(x: number, y: number, zoom: number) {
  const map = theMap();
  if (map) return steer(map, { x, y, zoom, at: state.cursor ?? undefined });
  const top = layer();
  const page = scroller(focused()) ?? [...top.querySelectorAll<HTMLElement>(".body, .scroll, .titles")].find((e) => e.scrollHeight > e.clientHeight + 1);
  page?.scrollBy({ top: -y * 16 });
}

export function act(a: PadAction) {
  // (a stick resting a little off centre must not take over from the mouse)
  if (a.kind === "stick" && !state.using && Math.hypot(a.x, a.y) < 0.5) return;
  if (!state.using) change({ using: true, released: false });
  if (a.kind === "take") settle();
  else if (a.kind === "move") {
    // On a map the left stick is the pointer, so only the D-pad jumps.
    if (!a.stick || !theMap()) move(a.dir);
  } else if (a.kind === "stick") point(a.x, a.y);
  else if (a.kind === "select") select();
  else if (a.kind === "back") back();
  else if (a.kind === "switch") turn(a.step);
  else look(a.x, a.y, a.zoom);
}
