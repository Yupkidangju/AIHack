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
  targetKey?: string;
  spell?: string;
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
  loads: ([number, number] | null)[];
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
  blockedMoves: Record<string, string>;
  overload: string | null;
  prayer: string;
  underfoot: string[];
  map: MapData;
  hud: {
    player: Player;
    campaign: Hero | null;
    conditions: { label: string; short: string }[];
  };
  level: Level;
  inventory: Row[];
  contents: Row[];
  actions: Action[];
  log: string[];
  prayerLogIndex?: number;
  state: string;
  score?: number;
  prompt?: { kind: string; action: string };
};
export type Slot = {
  role?: string;
  heroName?: string;
  slotId: string;
  writeProtected: boolean;
  version: string | null;
  error: string | null;
};
export type BookRow = {
  editor?: { token: string; hint: string; value: string | null };
  buc?: "Cursed" | "Uncursed" | "Blessed" | "BUC?";
  label: string;
  token: string | null;
  limit: number;
  letter: boolean;
};
export type BookPage = {
  name: string;
  keys: string;
  help: string;
  bulk: boolean;
  rows: BookRow[];
};
export type PickRow = { token: string; amount: number; letter?: string };
type Reply = {
  progress?: {
    shortcuts?: Record<string, string>;
    enabled: boolean;
    next: string | null;
    message: string;
  };
  directory?: { pages: BookPage[]; max_picks: number };
  completed?: {
    done: number;
    requested: number;
    turns: number;
    message: string;
  };
  heroName?: string;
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
  InvalidBinding: "Use an unassigned key from [ ] { } |.",
  InvalidName: "Use up to 12 letters or numbers, with spaces or hyphens.",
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
    [feedback, announce] = useState({ text: "", preferPrayer: false });
  const tell = useCallback((text: string, preferPrayer = false) => {
    announce({ text, preferPrayer });
  }, []);
  const [nextStep, queue] = useState<string | null>(null);
  const epoch = useRef(0);
  const interrupt = useCallback(() => {
    epoch.current++;
    queue(null);
  }, []);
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
      interrupt();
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
    [sync, tell, interrupt],
  );
  useEffect(() => {
    sync().catch(() => fail(messages.Unavailable));
  }, [sync]);
  const send = async (op: string, args: Record<string, unknown> = {}) => {
    const g = current.current;
    if (!g || active.current || fault) return false;
    const ticket = epoch.current;
    queue(null);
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
              heroName: answer.heroName,
              role: answer.view?.hud.campaign?.role,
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
        if (answer.completed) {
          const { done, requested, turns, message } = answer.completed;
          tell(
            [done + "/" + requested + " complete", turns + " turns", message]
              .filter(Boolean)
              .join(" · "),
            // 같은 턴에 뒤따르는 저장·거절 안내는 기도 위치를 상속하지 않는다.
            turns > 0 &&
              answer.turn !== g.turn &&
              answer.view?.prayerLogIndex != null,
          );
        }
        if (op === "submit" && answer.progress?.message) {
          const { message, next } = answer.progress;
          if (ticket === epoch.current) {
            tell(message);
            queue(next);
          } else if (next) tell("Stopped");
        }
        if (op === "save" || op === "load")
          tell(op === "save" ? "Game saved." : "Save restored.");
      } else if (
        code === "ActionRejected" ||
        code === "InvalidChoice" ||
        code === "InvalidBinding" ||
        code === "InvalidName" ||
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
  // Esc/초점 상실은 전달된 한 건의 결과를 받은 뒤 Rust의 잔여 예약도 버린다.
  useEffect(() => {
    if (
      !busy &&
      !fault &&
      !active.current &&
      !nextStep &&
      game?.progress?.next
    ) {
      void send("submit", { actionId: "flow:stop", choice: null });
    }
  }, [busy, fault, nextStep, game]);
  return {
    game,
    busy,
    fault,
    notice: feedback.text,
    preferPrayer: feedback.preferPrayer,
    nextStep,
    interrupt,
    tell,
    send,
    recover,
    active,
  };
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
  Z: "Cast",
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
