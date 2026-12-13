import { createRoot } from "react-dom/client";
import { useState, useEffect, useRef } from "react";
import {
  ChevronRight,
  Save,
  FolderOpen,
  DoorOpen,
  Play,
  Compass,
  ScrollText,
  Search,
  ArrowDownToLine,
  Clock,
  TriangleAlert,
  RefreshCw,
  Dices,
  Keyboard,
  ArrowLeft,
  Swords,
} from "lucide-react";
import "@fontsource/cinzel/latin-600.css";
import "@fontsource/inter/latin-400.css";
import "@fontsource/inter/latin-600.css";
import "@fontsource/ibm-plex-mono/latin-500.css";
import "./style.css";
import {
  useGame,
  shortcuts,
  moveKey,
  type Action,
  type Slot,
  type Row,
} from "./client";
import { Ruins, Crest } from "./Art";
import {
  Panel,
  Hero,
  Modal,
  Guide,
  rowLabel,
  matchesSearch,
  Legend,
  type Tab,
} from "./Panels";
import Dungeon from "./Dungeon";

type Dialog =
  | "guide"
  | "close"
  | "load"
  | "save"
  | "history"
  | "menu"
  | { pendingBuild: Record<string, string> }
  | null;
const writable = (slot: Slot) => !slot.writeProtected && !slot.error;

function App() {
  const {
    game: g,
    send,
    busy,
    active,
    notice,
    tell,
    fault,
    recover,
  } = useGame();
  const v = g?.view;
  const [creating, create] = useState(false);
  const [role, choose] = useState(0),
    [seed, enter] = useState("42"),
    [race, setRace] = useState(""),
    [alignment, setAlignment] = useState("");
  const [tab, setTab] = useState<Tab>("Pack"),
    [area, pane] = useState("Map"),
    [looking, look] = useState(false);
  const [modal, show] = useState<Dialog>(null),
    [selection, list] = useState<Action[]>([]),
    [caption, title] = useState(""),
    [match, find] = useState("");
  const [ask, confirm] = useState<Slot>();
  const hero = g?.builds?.[role];
  const noSlot = !g?.slots?.some(writable);
  const canLoad = g?.slots?.some((s) => s.version && !s.error);
  const limit = g?.slots?.some((s) => s.error)
    ? "No save slot is available right now. Refresh slots after the lock or storage issue is resolved."
    : "Both save slots are protected. Refreshing does not unlock them.";
  const end = v?.state === "Victory" || v?.state === "GameOver";
  const prompted = !!v?.prompt || v?.state === "MorePrompt";
  const log = useRef<HTMLDivElement>(null);
  const mapFocus = () => document.querySelector("canvas")?.focus();
  const slot = (id: string) => g?.slots?.find((s) => s.slotId === id);
  const quiet = () => {
    show(null);
    find("");
    list([]);
    confirm(undefined);
  };
  const close = () => {
    quiet();
    tell("");
  };
  const open = (m: Dialog) => {
    close();
    look(false);
    show(m);
  };
  const chooseTab = (t: Tab) => {
    setTab(t);
    pane("Kit");
    look(false);
  };
  const focusTab = (t: Tab) => {
    chooseTab(t);
    requestAnimationFrame(() =>
      document
        .querySelector<HTMLElement>(
          ".inventory .list button,.inventory .nav button",
        )
        ?.focus(),
    );
  };
  useEffect(() => {
    if (log.current) log.current.scrollTop = log.current.scrollHeight;
  }, [v, notice]);
  useEffect(() => {
    if (v) {
      create(false);
      pane("Map");
      setTab("Pack");
      look(false);
      requestAnimationFrame(mapFocus);
    }
  }, [g?.sessionId]);
  useEffect(() => {
    if (fault) quiet();
  }, [fault]);
  async function build(
    index: number,
    mode: "selected" | "role" | "legacy" = "selected",
  ) {
    const b = g?.builds?.[index];
    if (!b) return;
    const custom = mode === "selected" && (race || alignment);
    const payload: Record<string, string> =
      mode === "legacy"
        ? { mode: "legacy", seed }
        : custom
          ? {
              mode: "campaign",
              role: b.role,
              seed,
              race: race || b.defaultRace,
              alignment: alignment || b.defaultAlignment,
            }
          : { mode: "role", role: b.role, seed };
    // Slot availability can change while the player edits the character.
    const current = await recover(false);
    if (!current || current.view) return;
    if (!current.slots?.some(writable)) {
      open({ pendingBuild: payload });
      return;
    }
    void send("new", { build: payload });
  }
  function changeRole(i: number) {
    choose(i);
    setRace("");
    setAlignment("");
  }
  function submit(a: Action) {
    if (
      !v?.actions.some((cmd) => cmd.actionId === a.actionId) ||
      active.current
    )
      return;
    quiet();
    look(false);
    void send("submit", { actionId: a.actionId, choice: null });
  }
  function move(direction: string) {
    const a = v?.actions.find((a) =>
      direction === "Wait"
        ? a.kind === "Wait"
        : a.kind === "Move" && a.direction === direction,
    );
    if (a) submit(a);
    else tell("That direction is unavailable.");
  }
  function menu(name: string, actions: Action[]) {
    if (!actions.length) {
      tell("No available selection for " + name + ".");
      return;
    }
    open("menu");
    title(name);
    list(actions);
  }
  function item(i: Row) {
    menu(
      i.name,
      v!.actions.filter((a) => a.letter === i.letter),
    );
  }
  function command(kind: string) {
    const all = v!.actions.filter((a) => a.kind === kind);
    if (all.length === 1 && !all[0].letter && !all[0].direction) submit(all[0]);
    else menu(kind, all);
  }
  function slotAction(type: "load" | "save", s: Slot) {
    if (s.error) {
      void recover();
      return;
    }
    const version = s.version;
    quiet();
    void send(type, { slotId: s.slotId, expectedVersion: version }).then(
      (ok) => {
        if (ok) {
          tell(
            (type === "save" ? "Saved to " : "Loaded ") + s.slotId + " slot.",
          );
        }
      },
    );
  }
  useEffect(() => {
    const keydown = (e: KeyboardEvent) => {
      if (
        e.defaultPrevented ||
        e.isComposing ||
        e.metaKey ||
        e.altKey ||
        e.ctrlKey ||
        !g ||
        active.current ||
        fault
      )
        return;
      const key =
          e.shiftKey && /^[a-z]$/.test(e.key) ? e.key.toUpperCase() : e.key,
        dir = moveKey(e);
      if (
        e.target instanceof HTMLInputElement ||
        e.target instanceof HTMLSelectElement
      ) {
        if (!modal && key === "Escape") {
          e.preventDefault();
          if (creating) create(false);
          else mapFocus();
        }
        return;
      }
      if (e.repeat && (!dir || modal || prompted || !v || end)) return;
      if (modal) {
        if (modal === "menu" && key !== "Enter") {
          const matches = choices.filter(
            (a) => a.letter === key || a.direction === dir,
          );
          if (matches.length === 1) {
            e.preventDefault();
            submit(matches[0]);
          } else if (matches.length > 1) {
            e.preventDefault();
            list(matches);
            find("");
          }
        }
        return;
      }
      if (key === "Enter" && e.target instanceof HTMLButtonElement) return;
      if (!v) {
        if (key === "Enter") {
          e.preventDefault();
          if (creating) build(role);
          else create(true);
        } else if (creating && key === "Escape") create(false);
        else if (creating && key === "0") build(0, "legacy");
        else if (creating && /^[1-9]$/.test(key)) {
          void build(+key - 1, "role");
        } else if (key === "L") open("load");
        return;
      }
      if (prompted) {
        const a = v.actions.find((a) =>
          key === "Escape"
            ? a.kind === "Cancel"
            : v.state === "MorePrompt"
              ? key === "Enter" && a.kind === "Continue"
              : v.prompt?.kind === "direction"
                ? a.direction === dir
                : a.letter === key,
        );
        if (a) {
          e.preventDefault();
          submit(a);
        }
        return;
      }
      if (key === "Q" || (end && key === "N")) {
        open("close");
        return;
      }
      if (key === "L") {
        open("load");
        return;
      }
      if (end) return;
      if (looking) {
        if (key === "Escape") {
          look(false);
          mapFocus();
        }
        return;
      }
      if (dir) {
        e.preventDefault();
        move(dir);
      } else if (key === "S") {
        const s = slot("quick");
        if (s && !s.writeProtected) slotAction("save", s);
        else open("save");
      } else if (key === "i" || key === "C") focusTab("Pack");
      else if (key === "I") {
        pane("Map");
        look(true);
      } else if (key === "Z") focusTab("Spells");
      else if (key === "M") open("history");
      else if (key === "?") menu("Commands", v.actions);
      else if (key === "Escape") {
        pane("Map");
        mapFocus();
      } else if (["+", "=", "-"].includes(key))
        document
          .querySelector<HTMLButtonElement>(
            key === "-" ? '[aria-label="Zoom out"]' : '[aria-label="Zoom in"]',
          )
          ?.click();
      else if (shortcuts[key]) command(shortcuts[key]);
    };
    window.addEventListener("keydown", keydown);
    return () => window.removeEventListener("keydown", keydown);
  });
  function newRun() {
    changeRole(0);
    create(true);
    tell("");
  }
  const choices = selection.filter((a) =>
    matchesSearch(rowLabel(v!, a), match),
  );
  const dialog = fault ? (
    <Modal title="Session paused">
      <div className="dialogbody">
        <TriangleAlert />
        <p>{fault}</p>
        <button
          className="primary"
          onClick={() => void recover()}
          disabled={busy}
        >
          <RefreshCw />
          Refresh session
        </button>
      </div>
    </Modal>
  ) : modal && typeof modal === "object" ? (
    <Modal key="no-slot" title="No writable save slot" close={close}>
      <div className="dialogbody save-limit">
        <p>{limit}</p>
        <p className="warn">
          You cannot save this new run right now. Unsaved progress will be lost
          if you load a game, return to the title or quit.
        </p>
        <button className="primary" data-initial onClick={close}>
          Cancel
        </button>
        {canLoad && (
          <button onClick={() => open("load")}>
            <FolderOpen />
            Load existing game
          </button>
        )}
        <button
          className="subtle"
          onClick={() => {
            quiet();
            void send("new", { build: modal.pendingBuild });
          }}
        >
          Play without saving
        </button>
      </div>
    </Modal>
  ) : modal === "guide" ? (
    <Modal title="Field guide" close={close}>
      <Guide />
    </Modal>
  ) : modal === "close" ? (
    <Modal title="Return to title?" close={close}>
      <div className="dialogbody">
        <p>
          Unsaved progress will be lost. Your saved games will stay on disk.
        </p>
        <div className="buttons">
          <button data-initial onClick={close}>
            Cancel
          </button>
          <button
            className="primary"
            onClick={() => {
              quiet();
              void send("close");
            }}
          >
            Return to title
          </button>
        </div>
      </div>
    </Modal>
  ) : modal === "save" || modal === "load" ? (
    <Modal
      key={modal}
      title={modal === "save" ? "Save game" : "Load game"}
      close={close}
    >
      <div className="dialogbody">
        {ask ? (
          <>
            <p>
              {modal === "save"
                ? "Replace the saved game in the " + ask.slotId + " slot?"
                : "Loading this save replaces your current run."}
            </p>
            <div className="buttons">
              <button onClick={close}>Cancel</button>
              <button
                className="primary"
                onClick={() => slotAction(modal, ask)}
              >
                Confirm {modal}
              </button>
            </div>
          </>
        ) : (
          <>
            {g?.slots?.map((s) => (
              <button
                key={s.slotId}
                className="line slot"
                disabled={
                  (modal === "load" && !s.version && !s.error) ||
                  (modal === "save" && s.writeProtected)
                }
                onClick={() => {
                  if (s.error) slotAction(modal, s);
                  else if (modal === "load" ? !!v : !!s.version) confirm(s);
                  else slotAction(modal, s);
                }}
              >
                <span>
                  <strong>
                    {s.slotId === "quick" ? "Quick save" : "Alternate"}
                  </strong>
                  <small>
                    {s.error
                      ? "Locked · Refresh"
                      : s.writeProtected
                        ? "Protected · Load first"
                        : s.version
                          ? "Saved game"
                          : "Empty"}
                  </small>
                </span>
                <ChevronRight />
              </button>
            ))}
            {modal === "save" && noSlot ? (
              <div className="save-limit">
                <p className="warn">
                  You cannot save this run right now. {limit}
                </p>
                {canLoad && (
                  <>
                    <small>
                      Loading a game replaces your current progress. Unsaved
                      progress will be lost.
                    </small>
                    <button onClick={() => open("load")}>
                      <FolderOpen />
                      Load existing game
                    </button>
                  </>
                )}
              </div>
            ) : modal === "save" && g?.slots?.some((s) => s.writeProtected) ? (
              <small>
                Unloaded or changed saves are protected. Load the saved run or
                use another slot.
              </small>
            ) : null}
            <button
              className="subtle"
              onClick={() => {
                quiet();
                void recover();
              }}
            >
              <RefreshCw />
              Refresh slots
            </button>
          </>
        )}
      </div>
    </Modal>
  ) : modal === "history" && v ? (
    <Modal title="Message history" close={close}>
      <div className="history">
        {v.log.map((s, i) => (
          <p key={i}>{s}</p>
        ))}
      </div>
    </Modal>
  ) : modal === "menu" && v ? (
    <Modal title={caption} close={close}>
      <div className="dialogbody">
        {selection.length > 9 && (
          <input
            placeholder="Filter commands…"
            aria-label="Filter commands"
            value={match}
            onChange={(e) => find(e.target.value)}
          />
        )}
        <div className="menulist">
          {choices.map((a) => (
            <button key={a.actionId} className="line" onClick={() => submit(a)}>
              {rowLabel(v, a)}
              {a.letter ? <kbd>{a.letter}</kbd> : <ChevronRight />}
            </button>
          ))}
        </div>
      </div>
    </Modal>
  ) : prompted && v ? (
    <Modal
      key={g?.revision}
      title={v.prompt?.action ?? "Continue"}
      close={
        v.prompt
          ? () => submit(v.actions.find((a) => a.kind === "Cancel")!)
          : undefined
      }
    >
      <div className="dialogbody">
        <p>
          {v.prompt?.kind === "direction"
            ? "Choose a direction"
            : v.prompt
              ? "Choose an item"
              : v.log.at(-1)}
        </p>
        <div className="menulist">
          {v.actions.map((a) => (
            <button className="line" key={a.actionId} onClick={() => submit(a)}>
              {a.label}
            </button>
          ))}
        </div>
      </div>
    </Modal>
  ) : null;

  return (
    <>
      <main
        aria-busy={busy}
        data-turn={g?.turn}
        data-revision={g?.revision}
        className={v ? "play" : "titlepage"}
        onClickCapture={(e) => {
          if (active.current || e.detail > 1) {
            e.preventDefault();
            e.stopPropagation();
          }
        }}
      >
        {!v ? (
          <>
            <Ruins />
            <header>
              <div className="brand">
                <Crest />
                AIHack
              </div>
              <button onClick={() => open("guide")}>
                <Keyboard />
                Field guide
              </button>
            </header>
            {!g ? (
              <div role="status">Opening the dungeon…</div>
            ) : creating && hero ? (
              <section className="creation">
                <button className="back" onClick={() => create(false)}>
                  <ArrowLeft />
                  Back
                </button>
                <h1>Choose your path</h1>
                {noSlot && (
                  <p className="warn creation-limit" role="status">
                    No writable save slot. Check before starting.
                  </p>
                )}
                <form
                  onSubmit={(e) => {
                    e.preventDefault();
                    build(role);
                  }}
                >
                  <label>
                    Class
                    <select
                      value={role}
                      aria-label="Class"
                      onChange={(e) => changeRole(+e.target.value)}
                    >
                      {g.builds?.map((b, i) => (
                        <option value={i} key={b.role}>
                          {b.role}
                        </option>
                      ))}
                    </select>
                  </label>
                  <div className="twocol">
                    {(
                      [
                        ["Race", race || hero.defaultRace, hero.races, setRace],
                        [
                          "Alignment",
                          alignment || hero.defaultAlignment,
                          hero.alignments,
                          setAlignment,
                        ],
                      ] as const
                    ).map(([name, val, options, change]) => (
                      <label key={String(name)}>
                        {String(name)}
                        <select
                          value={String(val)}
                          onChange={(e) => change(e.target.value)}
                        >
                          {options.map((s) => (
                            <option key={s}>{s}</option>
                          ))}
                        </select>
                      </label>
                    ))}
                  </div>
                  <label>
                    World seed
                    <div className="seed">
                      <input
                        value={seed}
                        onChange={(e) => enter(e.target.value)}
                        inputMode="numeric"
                        maxLength={20}
                        required
                      />
                      <button
                        type="button"
                        aria-label="Random seed"
                        onClick={() =>
                          enter(
                            crypto
                              .getRandomValues(new BigUint64Array(1))[0]
                              .toString(),
                          )
                        }
                      >
                        <Dices />
                      </button>
                    </div>
                  </label>
                  <button type="submit" className="primary">
                    <Swords />
                    Begin adventure<kbd>Enter</kbd>
                  </button>
                  <button
                    type="button"
                    className="subtle"
                    onClick={() => build(0, "legacy")}
                  >
                    Play legacy dungeon <kbd>0</kbd>
                  </button>
                </form>
              </section>
            ) : (
              <section className="intro">
                <div className="eyebrow">
                  <i /> A dungeon expedition
                </div>
                <h1>
                  AI<span>Hack</span>
                </h1>
                <p>
                  Descend into the depths. Recover the Amulet of Yendor. Find
                  your way back.
                </p>
                <div className="introbuttons">
                  <button
                    className="primary"
                    aria-label="New game"
                    onClick={newRun}
                  >
                    <Play fill="currentColor" />
                    New game<kbd>Enter</kbd>
                  </button>
                  <button aria-label="Load game" onClick={() => open("load")}>
                    <FolderOpen />
                    Load game<kbd>L</kbd>
                  </button>
                </div>
              </section>
            )}
            <footer>
              <span>
                AIHack <b>·</b> Desktop
              </span>
              <span>Turn-based roguelike</span>
            </footer>
            {notice && (
              <div className="toast" role="status">
                {notice}
              </div>
            )}
          </>
        ) : (
          <>
            <header>
              <div className="brand">
                <Crest />
                AIHack
              </div>
              <div className="turn">
                <Clock />
                Turn <strong>{g.turn}</strong>
              </div>
              <div className="buttons">
                <button onClick={() => open("guide")} aria-label="Field guide">
                  <Keyboard />
                  <span>Guide</span>
                </button>
                <button onClick={() => open("save")} aria-label="Save game">
                  <Save />
                  <span>Save</span>
                </button>
                <button onClick={() => open("load")} aria-label="Load game">
                  <FolderOpen />
                  <span>Load</span>
                </button>
                <button
                  onClick={() => open("close")}
                  aria-label="Return to title"
                >
                  <DoorOpen />
                </button>
              </div>
            </header>
            <nav>
              {["Map", "Character", "Kit"].map((t) => (
                <button
                  aria-pressed={area === t}
                  onClick={() => pane(t)}
                  key={t}
                >
                  {t}
                </button>
              ))}
            </nav>
            <div className="workspace" data-area={area}>
              <Hero v={v} />
              <div className="center">
                <Dungeon
                  map={v.map}
                  level={v.level}
                  looking={looking}
                  setLooking={look}
                  move={move}
                />
                <div className="toolbar">
                  <button onClick={() => menu("Commands", v.actions)}>
                    <Compass />
                    Commands<kbd>?</kbd>
                  </button>
                  <button onClick={() => command("Search")}>
                    <Search />
                    Search<kbd>s</kbd>
                  </button>
                  <button onClick={() => command("Pickup")}>
                    <ArrowDownToLine />
                    Pick up<kbd>,</kbd>
                  </button>
                  <button onClick={() => command("Wait")}>
                    <Clock />
                    Wait<kbd>.</kbd>
                  </button>
                </div>
              </div>
              <Panel
                key={g.sessionId}
                v={v}
                tab={tab}
                select={chooseTab}
                submit={submit}
                detail={item}
              />
            </div>
            <section className="messages panel">
              <div className="panelhead">
                <h2>
                  <ScrollText />
                  Messages
                </h2>
                <button onClick={() => open("history")}>
                  History <kbd>M</kbd>
                  <ChevronRight />
                </button>
              </div>
              <div ref={log} className="feed" role="log">
                {v.log
                  .filter((l) => !l.startsWith(". turn"))
                  .slice(-5)
                  .map((line, i) => (
                    <div className={line.startsWith("!") ? "warn" : ""} key={i}>
                      {line}
                    </div>
                  ))}
                {notice && (
                  <div className="notice" role="status">
                    {notice}
                  </div>
                )}
              </div>
            </section>
            <footer>
              <button onClick={() => open("guide")} aria-label="Map legend">
                <Legend />
              </button>
              <span>{busy ? "Resolving…" : "Your turn"}</span>
            </footer>
            {end && (
              <div className="ending">
                <h1>{v.state === "Victory" ? "Ascended" : "Game over"}</h1>
                <p>Score {v.score}</p>
                <button onClick={() => open("close")}>Return to title</button>
              </div>
            )}
          </>
        )}
      </main>
      {dialog}
    </>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
