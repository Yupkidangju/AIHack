import { Directory } from "./Directory";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { useState, useEffect, useLayoutEffect, useRef } from "react";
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
  steps,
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
  visibleMap,
  type Tab,
} from "./Panels";
import Dungeon from "./Dungeon";
import {
  catalogSelection,
  commandMenu,
  itemMenu,
  type Choice,
  type Menu,
} from "./selection";

type Dialog =
  | "directory"
  | "floor"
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
    preferPrayer,
    nextStep,
    interrupt,
    tell,
    fault,
    recover,
  } = useGame();
  const v = g?.view;
  const [creating, setCreating] = useState(false);
  const [manual, setManual] = useState(false);
  const [heroName, setHeroName] = useState("");
  const beforeEdit = useRef("");
  const create = (next: boolean) => {
    if (!next) {
      setHeroName("");
      setManual(false);
    }
    if (next) tell("");
    setCreating(next);
  };
  const [role, choose] = useState(0),
    [seed, enter] = useState("42"),
    [race, setRace] = useState(""),
    [alignment, setAlignment] = useState("");
  const [tab, setTab] = useState<Tab>("Pack"),
    [area, pane] = useState("Map"),
    [looking, look] = useState(false);
  const [modal, show] = useState<Dialog>(null),
    [selection, list] = useState<Menu>(),
    [match, find] = useState("");
  const [ask, confirm] = useState<Slot>();
  const hero = g?.builds?.[role];
  const load = hero?.loads?.[hero.races.indexOf(race || hero.defaultRace)];
  const identity = [g?.heroName, v?.hud.campaign?.role]
    .filter(Boolean)
    .join(" · ");
  const noSlot = !g?.slots?.some(writable);
  const canLoad = g?.slots?.some((s) => s.version && !s.error);
  const limit = g?.slots?.some((s) => s.error)
    ? "No save slot is available right now. Refresh slots after the lock or storage issue is resolved."
    : "Both save slots are protected. Refreshing does not unlock them.";
  const end = v?.state === "Victory" || v?.state === "GameOver";
  const prompted = !!v?.prompt || v?.state === "MorePrompt";
  const log = useRef<HTMLDivElement>(null);
  const mapFocus = () => visibleMap()?.focus();
  const returnToMap = () => {
    const canvas = visibleMap();
    if (canvas) canvas.focus();
    else pane("Map");
  };
  // 좁은 화면에서 Map 탭이 DOM에 반영된 뒤에만 초점을 옮긴다.
  useLayoutEffect(() => {
    if (area === "Map") mapFocus();
  }, [area]);
  const slot = (id: string) => g?.slots?.find((s) => s.slotId === id);
  const quiet = () => {
    show(null);
    find("");
    list(undefined);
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
  // 다음 프레임까지 미루면 뒤이은 검색 입력이나 Esc의 초점을 빼앗는다.
  const pendingTabFocus = useRef(false);
  const focusActiveTab = () =>
    document
      .querySelector<HTMLElement>('.inventory .nav button[aria-pressed="true"]')
      ?.focus();
  useLayoutEffect(() => {
    if (!pendingTabFocus.current) return;
    pendingTabFocus.current = false;
    if (area === "Kit") focusActiveTab();
  }, [area, tab]);
  const focusTab = (t: Tab) => {
    if (area === "Kit" && tab === t) focusActiveTab();
    else pendingTabFocus.current = true;
    chooseTab(t);
  };
  useLayoutEffect(() => {
    const el = log.current;
    if (!el) return;
    // 공개 이력 순서를 보존하고 이번 기도 결과부터 보이게 한다.
    const position = () => {
      const prayer = el.querySelector<HTMLElement>("[data-prayer]");
      el.scrollTop =
        prayer && (!notice || preferPrayer)
          ? Math.max(0, prayer.offsetTop - 2)
          : el.scrollHeight;
    };
    position();
    const resize = new ResizeObserver(position);
    resize.observe(el);
    return () => resize.disconnect();
  }, [v, notice, preferPrayer]);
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
              mode: "equipped-v2",
              heroName,
              role: b.role,
              seed,
              race: race || b.defaultRace,
              alignment: alignment || b.defaultAlignment,
            }
          : { mode: "equipped-v2", heroName, role: b.role, seed };
    if (manual && mode !== "legacy") {
      payload.mode = custom ? "campaign" : "role";
      delete payload.heroName;
    }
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
    else tell(v?.blockedMoves[direction] ?? "That direction is unavailable.");
  }
  function menu(next: Menu) {
    if (!next.rows.length) {
      tell("No available selection for " + next.title + ".");
      return;
    }
    open("menu");
    list(next);
  }
  // 같은 모달에서 단계만 바뀌면 호출 행의 복귀 위치는 그대로 둔다.
  useLayoutEffect(() => {
    if (selection)
      document
        .querySelector<HTMLElement>("dialog[open] .menulist .line:enabled")
        ?.focus();
  }, [selection]);
  const topic = useRef<string | undefined>(undefined);
  async function directory(floor = false, initial?: string) {
    if (prompted || end || active.current) return;
    topic.current = initial;
    if (await send("submit", { picks: [] }))
      open(floor ? "floor" : "directory");
  }
  function catalog() {
    menu({
      title: "Commands",
      catalog: true,
      rows: v!.actions.map((action) => ({ action })),
    });
  }
  function item(i: Row) {
    menu(itemMenu(v!, i));
  }
  function run(next: Menu | Action) {
    if ("rows" in next) menu(next);
    else submit(next);
  }
  function fromCatalog(a: Action) {
    run(catalogSelection(v!, a));
  }
  function chooseRow(row: Choice) {
    if ("next" in row) menu(row.next);
    else if (selection?.catalog) fromCatalog(row.action);
    else submit(row.action);
  }
  function command(kind: string) {
    const next = commandMenu(v!, kind);
    if (kind === "Pray" && "rows" in next && !next.rows.length) tell(v!.prayer);
    else run(next);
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
  // 지도에서 시작한 누름만 반복한다. 검색·조사·모달의 키는 복귀 후 이어지지 않는다.
  const motion = useRef<string | null>(null);
  const countInput = useRef<string | null>(null);
  const saveWhenReady = useRef(false);
  const quickSave = () => {
    const s = slot("quick");
    if (s && !s.writeProtected) slotAction("save", s);
    else open("save");
  };
  const control = (action: string) =>
    send("submit", { actionId: "flow:" + action, choice: null });
  const previewTravel = (coords: string) => {
    motion.current = "t" + coords + "/";
    void control("preview/" + coords);
  };
  // pointerdown과 click 사이에 취소가 들어와도 같은 누름을 일반 이동으로 해석하지 않는다.
  const mapPress = useRef<"motion" | "stop" | null>(null);
  function motionClick(pos: { x: number; y: number } | null, dir?: string) {
    const press = mapPress.current;
    mapPress.current = null;
    if (press === "stop") return true;
    const mode = motion.current;
    if (mode === null) return press === "motion";
    if (active.current) return true;
    if (!pos || !mode) movementKey("Escape", undefined);
    else if (mode.startsWith("t")) previewTravel(pos.x + "," + pos.y);
    else movementKey("", dir);
    return true;
  }

  function movementKey(key: string, dir: string | undefined) {
    const value = motion.current;
    motion.current = null;
    if (value === null) {
      motion.current = "";
      tell("r Run · q Quiet · u Rush · g Go · n Step · f Fight · t Travel");
    } else if (key === "Escape") tell("Move cancelled");
    else if (key === "S") quickSave();
    else if (value === "") {
      const modes: Record<string, string> = {
        r: "run",
        q: "quiet",
        u: "rush",
        g: "go",
        n: "nopickup",
        f: "fight",
      };
      if (key === "t") {
        motion.current = "t";
        tell("Travel · click map or enter x,y");
      } else if (Object.hasOwn(modes, key)) {
        motion.current = modes[key];
        tell(modes[key] + " · direction or Esc");
      } else tell("Move cancelled");
    } else if (value.startsWith("t")) {
      const coords = value.slice(1);
      if (key === "Enter" && coords.endsWith("/"))
        void control("move/travel/" + coords.slice(0, -1));
      else if (key === "Enter" && /^[0-9]{1,5},[0-9]{1,5}$/.test(coords))
        previewTravel(coords);
      else if (key === "Backspace" || /^[0-9,]$/.test(key)) {
        const raw = coords.replace(/\/$/, "");
        const next = key === "Backspace" ? raw.slice(0, -1) : raw + key;
        motion.current = "t" + next.slice(0, 12);
        tell("Travel x,y · " + motion.current.slice(1) + " · Enter");
      } else tell("Travel cancelled");
    } else if (dir && dir !== "Wait") void control("move/" + value + "/" + dir);
    else tell("Move cancelled · direction required");
  }
  const timer = useRef<number | undefined>(undefined);
  function cancelSteps() {
    window.clearTimeout(timer.current);
    interrupt();
    countInput.current = null;
    motion.current = null;
  }
  useLayoutEffect(() => {
    const stop = (event?: Event) => {
      if (event?.type === "pointerdown") {
        mapPress.current = null;
        if (event.target === visibleMap()) {
          if (motion.current !== null) {
            mapPress.current = "motion";
            return;
          }
          if (nextStep || active.current) mapPress.current = "stop";
        }
      }
      if (nextStep || countInput.current !== null || motion.current !== null)
        tell("Stopped");
      cancelSteps();
    };
    const resize = () => {
      if (!visibleMap()) stop();
    };
    const focus = (e: FocusEvent) => {
      if (e.target !== visibleMap()) stop();
    };
    window.addEventListener("blur", stop);
    window.addEventListener("pointerdown", stop, true);
    window.addEventListener("focusin", focus);
    window.addEventListener("resize", resize);
    document.addEventListener("visibilitychange", stop);
    return () => {
      window.removeEventListener("blur", stop);
      window.removeEventListener("pointerdown", stop, true);
      window.removeEventListener("focusin", focus);
      window.removeEventListener("resize", resize);
      document.removeEventListener("visibilitychange", stop);
    };
  });
  useLayoutEffect(() => {
    if (fault || !v) {
      saveWhenReady.current = false;
      return;
    }
    if (busy) return;
    if (saveWhenReady.current) {
      saveWhenReady.current = false;
      quickSave();
      return;
    }
    if (!nextStep) return;
    if (
      modal ||
      prompted ||
      end ||
      looking ||
      !visibleMap() ||
      document.hidden
    ) {
      cancelSteps();
      return;
    }
    timer.current = window.setTimeout(() => {
      if (!active.current && visibleMap() && !document.hidden)
        void control(nextStep);
    }, 180);
    return () => window.clearTimeout(timer.current);
  }, [
    nextStep,
    busy,
    fault,
    modal,
    prompted,
    end,
    looking,
    area,
    g?.sessionId,
  ]);
  const heldMove = useRef<string | null>(null);
  useLayoutEffect(() => {
    const clear = () => {
      heldMove.current = null;
    };
    const release = (e: KeyboardEvent) => {
      if (heldMove.current === e.code) clear();
    };
    const checkMap = () => {
      if (!visibleMap()) clear();
    };
    clear();
    window.addEventListener("resize", checkMap);
    window.addEventListener("keyup", release);
    window.addEventListener("blur", clear);
    window.addEventListener("focusin", clear);
    return () => {
      window.removeEventListener("resize", checkMap);
      window.removeEventListener("keyup", release);
      window.removeEventListener("blur", clear);
      window.removeEventListener("focusin", clear);
    };
  }, [g?.sessionId, modal, looking, prompted, end, creating, area]);

  function navigateConditions(e: React.KeyboardEvent<HTMLDivElement>) {
    if (e.nativeEvent.isComposing || e.altKey || e.metaKey || e.ctrlKey) return;
    const dir = moveKey(e.nativeEvent);
    if (e.key !== "Escape" && !dir) return;
    e.preventDefault();
    e.stopPropagation();
    heldMove.current = null;
    const strip = e.currentTarget;
    switch (e.key) {
      case "Escape":
        look(false);
        returnToMap();
        return;
      case "Home":
        strip.scrollLeft = 0;
        return;
      case "End":
        strip.scrollLeft = strip.scrollWidth;
        return;
      case "PageUp":
      case "PageDown":
        strip.scrollLeft += (e.key === "PageUp" ? -1 : 1) * strip.clientWidth;
        return;
    }
    // 방향 별칭도 같은 행 안에서만 이동한다. 대기는 스크롤 없이 소비한다.
    const step = steps[dir];
    if (step) strip.scrollLeft += (step[0] || step[1]) * 64;
  }

  // 새 턴이 화면에 보이기 전에 같은 리비전의 입력 후보로 교체한다.
  useLayoutEffect(() => {
    const keydown = (e: KeyboardEvent) => {
      if (!e.repeat) {
        heldMove.current = null;
        if (!["Shift", "Control", "Alt", "Meta"].includes(e.key)) {
          if (nextStep || active.current) {
            if (
              active.current &&
              e.shiftKey &&
              e.key.toLowerCase() === "s" &&
              !modal &&
              !prompted &&
              !end &&
              v
            )
              saveWhenReady.current = true;
            cancelSteps();
            if (e.key === "Escape") {
              e.preventDefault();
              tell("Stopped");
              return;
            }
          }
        }
      } else if (
        nextStep ||
        countInput.current !== null ||
        motion.current !== null
      ) {
        e.preventDefault();
        return;
      }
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
      let key =
          e.shiftKey && /^[a-z]$/.test(e.key) ? e.key.toUpperCase() : e.key,
        dir = moveKey(e);
      if (
        e.target instanceof HTMLInputElement ||
        e.target instanceof HTMLSelectElement
      ) {
        if (!modal && key === "Escape") {
          e.preventDefault();
          if (creating) create(false);
          else returnToMap();
        }
        return;
      }
      if (e.repeat && (!dir || modal || prompted || !v || end)) {
        e.preventDefault();
        return;
      }
      if (modal) {
        if (modal === "menu" && key !== "Enter") {
          const rows = choices.filter((row) =>
            row.direction ? row.direction === dir : row.key === key,
          );
          if (rows.length === 1) {
            e.preventDefault();
            chooseRow(rows[0]);
          }
        }
        return;
      }
      const extra = g.progress?.shortcuts?.[key];
      if (
        typeof extra === "string" &&
        !prompted &&
        !looking &&
        !end &&
        v &&
        e.target === visibleMap() &&
        !e.code.startsWith("Numpad") &&
        countInput.current === null &&
        motion.current === null
      ) {
        e.preventDefault();
        if (extra.startsWith("#")) {
          void directory(false, extra.slice(1));
          return;
        }
        key = extra;
        dir = key === "." ? "Wait" : "";
      }
      if (
        !end &&
        !prompted &&
        !looking &&
        v &&
        visibleMap() &&
        countInput.current === null &&
        (key === ";" || motion.current !== null)
      ) {
        e.preventDefault();
        movementKey(key, dir);
        return;
      }
      if (
        !end &&
        !prompted &&
        !looking &&
        v &&
        visibleMap() &&
        (countInput.current !== null || ["&", "^", "@"].includes(key))
      ) {
        e.preventDefault();
        const value = countInput.current;
        if (value === null) {
          if (key === "&") {
            countInput.current = "";
            tell("Count 1–99 · Enter, then move / . / s");
          } else void control(key === "@" ? "auto" : "redo");
        } else if (key === "Escape") {
          countInput.current = null;
          tell("Count cancelled");
        } else if (key === "S") {
          countInput.current = null;
          quickSave();
        } else if (value.endsWith("/")) {
          countInput.current = null;
          const action = dir || (key === "s" ? "Search" : "");
          if (action) void control("count/" + value + action);
          else tell("Count cancelled · use a direction, . or s");
        } else if (key === "Enter" && /^[1-9][0-9]?$/.test(value)) {
          countInput.current = value + "/";
          tell("Count " + value + " · move / . / s");
        } else if (key === "Enter") {
          countInput.current = null;
          tell("Count must be 1–99");
        } else {
          // 33번째 자리부터는 잘린 접두부를 실행하지 않고 취소만 허용한다.
          const digits =
            value.length > 32
              ? value
              : key === "Backspace"
                ? value.slice(0, -1)
                : /^[0-9]$/.test(key)
                  ? value + key
                  : value;
          countInput.current = digits;
          tell(
            digits.length > 32
              ? "Count too long · Enter or Esc to reset"
              : digits.length > 2 || digits.startsWith("0")
                ? "Count must be 1–99 · Backspace to edit"
                : "Count " + digits + " · Enter",
          );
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
        else if (creating && key === "F3" && !heroName) {
          e.preventDefault();
          setManual(!manual);
        } else if (creating && key === "0") build(0, "legacy");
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
      if (!end && (key === "#" || key === ":")) {
        e.preventDefault();
        void directory(key === ":");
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
        if (!visibleMap()) {
          heldMove.current = null;
          return;
        }
        if (e.repeat && heldMove.current !== e.code) return;
        heldMove.current = e.code;
        move(dir);
      } else if (key === "S") {
        quickSave();
      } else if (key === "i" || key === "C") focusTab("Pack");
      else if (key === "I") {
        pane("Map");
        look(true);
      } else if (key === "M") open("history");
      else if (key === "?") catalog();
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
  const label = (row: Choice) =>
    "action" in row ? rowLabel(v!, row.action) : row.label;
  const choices =
    selection?.rows.filter((row) => matchesSearch(label(row), match)) ?? [];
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
  ) : (modal === "directory" || modal === "floor") && g?.directory ? (
    <Directory
      initial={topic.current}
      maxPicks={g.directory.max_picks}
      pages={g.directory.pages}
      floor={modal === "floor"}
      close={close}
      edit={(spec) => {
        flushSync(quiet);
        void send("submit", { actionId: "journal:" + spec, choice: null });
      }}
      execute={(picks) => {
        // 호출 버튼으로의 모달 초점 복귀를 끝낸 뒤에만 새 실행을 시작한다.
        flushSync(quiet);
        void send("submit", { picks });
      }}
    />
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
      <p>
        ; then r run / q quiet / u rush / g go / n step / f fight + direction, t
        travel · &amp; count → Enter → move / . / s · ^ redo · @ auto pickup (1
        turn per item) · Esc stop
      </p>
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
                    {s.heroName && " · " + s.heroName}
                    {s.role && " · " + s.role}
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
      {identity && <strong>{identity}</strong>}
      <div className="history">
        {v.log.map((s, i) => (
          <p key={i}>{s}</p>
        ))}
      </div>
    </Modal>
  ) : modal === "menu" && v && selection ? (
    <Modal title={selection.title} close={close}>
      <div className="dialogbody">
        {selection.rows.length > 9 && (
          <input
            placeholder="Filter commands…"
            aria-label="Filter commands"
            value={match}
            onChange={(e) => find(e.target.value)}
            onKeyDown={(e) => {
              if (e.key !== "Enter" || e.nativeEvent.isComposing) return;
              e.preventDefault();
              if (e.repeat) return;
              if (match.trim() && choices.length === 1) chooseRow(choices[0]);
              else
                e.currentTarget.parentElement
                  ?.querySelector<HTMLElement>(".line:enabled")
                  ?.focus();
            }}
          />
        )}
        <div className="menulist">
          {selection.catalog &&
            !v.actions.some((a) => a.kind === "Pray") &&
            matchesSearch(v.prayer, match) && (
              <button className="line" disabled>
                {v.prayer}
              </button>
            )}
          {choices.map((row, index) => (
            <button
              key={"action" in row ? row.action.actionId : row.label + row.key}
              data-initial={index === 0 ? true : undefined}
              className="line"
              onClick={() => chooseRow(row)}
            >
              {label(row)}
              {row.key ? <kbd>{row.key}</kbd> : <ChevronRight />}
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
                    {manual
                      ? "Manual replay · F3 to exit"
                      : "Hero name (optional)"}
                    <input
                      disabled={manual}
                      aria-label="Hero name"
                      autoComplete="off"
                      value={heroName}
                      placeholder={hero.role}
                      onFocus={() => {
                        beforeEdit.current = heroName;
                      }}
                      onChange={(e) => {
                        tell("");
                        setHeroName(e.target.value);
                      }}
                      onKeyDown={(e) => {
                        e.stopPropagation();
                        if (e.nativeEvent.isComposing) return;
                        if (e.key === "Enter" || e.key === "Escape") {
                          e.preventDefault();
                          if (e.key === "Escape")
                            setHeroName(beforeEdit.current);
                          e.currentTarget.blur();
                        }
                      }}
                    />
                  </label>
                  {notice && (
                    <div className="warn" role="status">
                      {notice}
                    </div>
                  )}
                  {load && (
                    <div className="starting-load">
                      Load {load[0]}/{load[1]} · {load[1] - load[0]} free
                      {!heroName && !manual && " · F3 old replay"}
                    </div>
                  )}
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
            {!creating && notice && (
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
                <span className="hero-identity" title={identity}>
                  {identity || "AIHack"}
                </span>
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
                  motionClick={motionClick}
                  map={v.map}
                  level={v.level}
                  looking={looking}
                  setLooking={look}
                  move={move}
                />
                {v.underfoot.length > 0 && (
                  <div className="underfoot" aria-label="Underfoot">
                    <button onClick={() => command("Pickup")}>
                      Underfoot: {v.underfoot.join(" · ")}
                    </button>
                  </div>
                )}
                <div className="toolbar">
                  <button
                    className="index-open"
                    aria-label="Command directory"
                    title="Directory (#) · Underfoot (:)"
                    onClick={() => void directory()}
                  >
                    #
                  </button>
                  <button onClick={catalog}>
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
                submit={fromCatalog}
                detail={item}
              />
            </div>
            <section className="messages panel">
              <div className="panelhead">
                <h2>
                  <ScrollText />
                  Messages
                </h2>
                <span className="prayer">
                  {g?.progress?.enabled ? "Auto ON · " : ""}
                  {v.prayer}
                </span>
                <button onClick={() => open("history")}>
                  History <kbd>M</kbd>
                  <ChevronRight />
                </button>
              </div>
              {v.hud.conditions.length > 0 && (
                <div
                  className="conditions"
                  role="status"
                  aria-label="Current conditions"
                  aria-description="Use arrows, Home or End to scroll. Escape returns to the map."
                  onKeyDown={navigateConditions}
                  tabIndex={0}
                >
                  {v.hud.conditions.map((effect) => effect.label).join(" · ")}
                </div>
              )}
              <div ref={log} className="feed" role="log">
                {v.log.map((line, i) =>
                  line.startsWith(". turn") ? null : (
                    <div
                      className={line.startsWith("!") ? "warn" : ""}
                      key={i}
                      data-prayer={i === v.prayerLogIndex || undefined}
                    >
                      {line}
                    </div>
                  ),
                )}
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
              <span className={v.overload ? "overloaded" : undefined}>
                {v.overload ?? (busy ? "Resolving…" : "Your turn")}
              </span>
            </footer>
            {end && (
              <div className="ending">
                <h1>{v.state === "Victory" ? "Ascended" : "Game over"}</h1>
                <p>{identity}</p>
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
