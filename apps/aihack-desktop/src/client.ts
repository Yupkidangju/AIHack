import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";

export type Pos = { x: number; y: number };
export type Level = { branch: string; depth: number };
export type Facts = {
  buc?: string;
  bonus?: number;
  uses?: number;
  erosion?: number;
  bill?: { origin: Level; unit_price: number };
};
export type Row = {
  letter?: string;
  name: string;
  quantity: number;
  glyph?: string;
  equipped?: string;
  active?: boolean;
  locked?: boolean;
  count?: number;
  facts?: Facts;
  container?: string;
  takeActionId?: string | null;
};
export type Action = {
  actionId: string;
  label: string;
  kind: string;
  letter?: string;
  direction?: string;
};
export type MapData = {
  width: number;
  height: number;
  player: Pos;
  tiles: {
    pos: Pos;
    glyph: string;
    visible: boolean;
    tile: string | Record<string, string>;
    engraving?: string;
  }[];
  entities: {
    pos: Pos;
    name: string;
    glyph: string;
    hp: number | null;
    item: boolean;
    facts?: Facts;
    faction?: string;
  }[];
};
export type Build = {
  role: string;
  races: string[];
  alignments: string[];
  defaultAlignment: string;
  defaultRace: string;
};
type Hero = {
  role: string;
  race: string;
  alignment: string;
  carriedWeight: number;
  carryingCapacity: number;
  xp: number;
  level: number;
  hasAmulet: boolean;
  attributes: Record<string, number>;
  skills: {
    category: string;
    rank: string;
    practice: number;
    ready: boolean;
  }[];
  spellFailureRates: [string, number][];
};
type Player = {
  hp: number;
  maxHp: number;
  mp: number;
  maxMp: number;
  hunger: number;
  gold: number;
  ac: number;
  shopDebt: number;
  blindfolded: boolean;
  poisonTurns: number;
  blindTurns: number;
  confusedTurns: number;
  fastTurns: number;
  stunnedTurns: number;
  levitationTurns: number;
  invisibleTurns: number;
  paralysisTurns: number;
  hallucinating: boolean;
};
export type View = {
  map: MapData;
  hud: { player: Player; campaign: Hero | null };
  level: Level;
  inventory: Row[];
  contents: Row[];
  actions: Action[];
  log: string[];
  state: string;
  score?: number;
  prompt?: { kind: string; action: string };
};
export type Slot = {
  slotId: string;
  writeProtected: boolean;
  version: string | null;
  error: string | null;
};
type Reply = {
  sessionId: string;
  nextRequestId: string;
  revision: string;
  status: string;
  turn: string;
  view?: View;
  slots?: Slot[];
  builds?: Build[];
  errorCode?: string;
  slotVersion?: string;
};
const messages: Record<string, string> = {
  InvalidBuild: "Select an allowed character combination.",
  InvalidSeed: "Use an unsigned decimal seed up to 18446744073709551615.",
  ActionRejected: "Action rejected. No turn spent.",
  InvalidChoice: "Selection expired. Choose again.",
  Conflict:
    "The save changed in another window. Load it explicitly or use another slot.",
  InvalidSave:
    "This save is damaged or unsupported. Your current run is unchanged.",
  Busy: "The slot or session is busy. Wait for it to unlock.",
  Unavailable:
    "The session is unavailable. Restart and load your last save. Unsaved progress may be lost.",
  Storage: "Check access to the save folder.",
};
export function useGame() {
  const [game, set] = useState<Reply>(),
    [busy, lock] = useState(false),
    [fault, fail] = useState(""),
    [notice, tell] = useState("");
  const active = useRef(false),
    current = useRef<Reply | undefined>(undefined);
  const install = (r: Reply) => {
    current.current = r;
    set(r);
  };
  const sync = useCallback(async () => {
    const r = await invoke<Reply>("game_view", { v: 1 });
    if (r.status !== "ok") throw Error();
    install(r);
    return r;
  }, []);
  const recover = useCallback(
    async (announce = true) => {
      if (active.current) return;
      active.current = true;
      lock(true);
      try {
        const reply = await sync();
        fail("");
        if (announce)
          tell("Session refreshed. Check the current turn before continuing.");
        return reply;
      } catch {
        fail(messages.Unavailable);
      } finally {
        active.current = false;
        lock(false);
      }
    },
    [sync],
  );
  useEffect(() => {
    sync().catch(() => fail(messages.Unavailable));
  }, [sync]);
  const send = async (op: string, args: Record<string, unknown> = {}) => {
    const g = current.current;
    if (!g || active.current || fault) return false;
    active.current = true;
    lock(true);
    tell("");
    const header = {
      v: 1,
      sessionId: g.sessionId,
      requestId: g.nextRequestId,
      expectedRevision: g.revision,
    };
    let timer: number | undefined;
    try {
      const answer = await Promise.race([
        invoke<Reply>("game_" + op, { header, ...args }),
        new Promise<never>((_, reject) => {
          timer = window.setTimeout(() => reject("Timeout"), 10000);
        }),
      ]);
      const ok = answer.status === "ok";
      const slots = g.slots?.map((s) =>
        s.slotId === args.slotId && answer.slotVersion
          ? {
              ...s,
              version: answer.slotVersion,
              error: null,
              writeProtected: false,
            }
          : s,
      );
      install({
        ...answer,
        slots,
        builds: g.builds,
        view:
          answer.view ??
          (answer.sessionId === g.sessionId ? g.view : undefined),
      });
      const code = answer.errorCode;
      if (ok) {
        if (op === "save" || op === "load")
          tell(op === "save" ? "Game saved." : "Save restored.");
      } else if (
        code === "ActionRejected" ||
        code === "InvalidChoice" ||
        code === "InvalidBuild" ||
        code === "InvalidSeed"
      )
        tell(messages[code]);
      else
        fail(
          messages[code ?? ""] ??
            "The session changed. Refresh to check its current state.",
        );
      return ok;
    } catch (e) {
      fail(
        e === "Timeout"
          ? "The reply is delayed. Refresh to verify the current turn. No action will be resent."
          : (messages[String(e)] ??
              "Could not confirm the action. Refresh the session before continuing."),
      );
      return false;
    } finally {
      clearTimeout(timer);
      active.current = false;
      lock(false);
    }
  };
  return { game, busy, fault, notice, tell, send, recover, active };
}
export const directions: Record<string, string> = {
  ArrowUp: "North",
  ArrowLeft: "West",
  ArrowRight: "East",
  ArrowDown: "South",
  Home: "NorthWest",
  End: "SouthWest",
  PageUp: "NorthEast",
  PageDown: "SouthEast",
  "1": "SouthWest",
  "2": "South",
  "3": "SouthEast",
  "4": "West",
  "6": "East",
  "7": "NorthWest",
  "8": "North",
  "9": "NorthEast",
  y: "NorthWest",
  k: "North",
  u: "NorthEast",
  h: "West",
  l: "East",
  b: "SouthWest",
  j: "South",
  n: "SouthEast",
};
export const steps: Record<string, [number, number]> = {
  North: [0, -1],
  South: [0, 1],
  East: [1, 0],
  West: [-1, 0],
  NorthEast: [1, -1],
  NorthWest: [-1, -1],
  SouthEast: [1, 1],
  SouthWest: [-1, 1],
};
export function moveKey(e: KeyboardEvent) {
  const key = e.code.startsWith("Numpad")
    ? e.code.slice(6)
    : e.shiftKey && e.key.length === 1
      ? e.key.toUpperCase()
      : e.key;
  return key === "5" || key === "." || key === "Clear"
    ? "Wait"
    : directions[key];
}
export const shortcuts: Record<string, string> = {
  s: "Search",
  ",": "Pickup",
  w: "Wield",
  e: "Wear",
  P: "PutOn",
  q: "Quaff",
  f: "Eat",
  r: "Read",
  d: "Drop",
  t: "Throw",
  z: "Zap",
  o: "Open",
  c: "Close",
  K: "Kick",
  p: "Pray",
  x: "TakeOff",
  T: "RemoveRing",
  B: "EnterBranch",
  a: "Apply",
  g: "Drink",
  "<": "Ascend",
  ">": "Descend",
  O: "Offer",
  V: "Invoke",
  X: "Enhance",
  v: "Dip",
  E: "Engrave",
};
