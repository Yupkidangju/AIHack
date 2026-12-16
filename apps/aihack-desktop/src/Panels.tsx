import { useState, useRef, useEffect, type ReactNode } from "react";
import {
  BookOpen,
  Search,
  X,
  ArrowDownUp,
  Backpack,
  Shield,
  Sword,
  Coins,
  Heart,
  Droplet,
  ChevronRight,
  ScrollText,
  PackageOpen,
  WandSparkles,
  Terminal,
  Sparkles,
  Keyboard,
  CircleHelp,
} from "lucide-react";
import type { View, Row, Action } from "./client";
import { Crest } from "./Art";

// 넓은 화면에서는 Kit를 선택해도 지도가 보인다. 실제 CSS 배치를 기준으로 한다.
export function visibleMap() {
  const canvas = document.querySelector("canvas");
  return canvas?.getClientRects().length ? canvas : null;
}

function restoreFocus(before: Element | null) {
  if (
    before instanceof HTMLElement &&
    before !== document.body &&
    before.isConnected
  ) {
    before.focus();
    if (document.activeElement === before) return;
  }
  // 창 축소 시 호출 행이 DOM에 남아도 숨겨진 패널에는 초점을 줄 수 없다.
  const fallback =
    visibleMap() ??
    document.querySelector<HTMLButtonElement>(
      '.play nav button[aria-pressed="true"]',
    );
  fallback?.focus();
}

export function Modal({
  title,
  close,
  children,
}: {
  title: string;
  close?: () => void;
  children: ReactNode;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const el = ref.current!,
      before = document.activeElement;
    el.showModal();
    (
      el.querySelector<HTMLElement>("[data-initial]") ||
      el.querySelector<HTMLElement>("button")
    )?.focus();
    return () => {
      el.close();
      restoreFocus(before);
    };
  }, []);
  return (
    <dialog
      ref={ref}
      aria-label={title}
      onCancel={(e) => {
        e.preventDefault();
        close?.();
      }}
      onClick={(e) => {
        if (e.target === ref.current) close?.();
      }}
    >
      <section>
        <div className="panelhead">
          <h2>{title}</h2>
          {close && (
            <button aria-label="Dismiss" onClick={close}>
              <X />
            </button>
          )}
        </div>
        {children}
      </section>
    </dialog>
  );
}
export function Guide() {
  return (
    <div className="guide">
      <div className="eyebrow">
        <Keyboard />
        Keyboard
      </div>
      {[
        ["Move or attack", "Arrows · 1–9 · yuhjklbn"],
        ["Wait", "5 · ."],
        ["Inspect · zoom", "I · + / −"],
        ["Inventory · contents", "i · C"],
        ["Wield · wear · put on", "w · e · P"],
        ["Eat · quaff · read", "f · q · r"],
        ["Open · close · kick", "o · c · K"],
        ["Search · pick up", "s · ,"],
        ["Cast · zap", "Z · z"],
        ["Stairs · branch", "< > · B"],
        ["Directory · underfoot", "# · :"],
        ["Commands · history", "? · M"],
        ["Save · load · title", "S · L · Q"],
        ["Dismiss", "Esc"],
      ].map(([l, k]) => (
        <div className="between" key={l}>
          <span>{l}</span>
          <kbd>{k}</kbd>
        </div>
      ))}
      <p>
        Click an adjacent cell to move or attack. Click farther away to inspect.
        Lit cells show what you can see. Dim cells are remembered.
      </p>
    </div>
  );
}
function Meter({
  label,
  value,
  total,
  color,
}: {
  label: string;
  value: number;
  total: number;
  color: string;
}) {
  return (
    <div className={"meter " + color}>
      <div className="between">
        <span>
          {label === "Health" ? <Heart /> : <Droplet />}
          {label}
        </span>
        <code>
          {value} / {total}
        </code>
      </div>
      <meter
        aria-label={label}
        value={value}
        max={Math.max(1, total)}
        min="0"
      />
    </div>
  );
}
export function Hero({ v }: { v: View }) {
  const { player: p, campaign: c } = v.hud;
  const effects = v.hud.conditions.map((effect) => effect.label);
  if (c?.hasAmulet) effects.push("Amulet of Yendor");
  const equipment = v.inventory.filter((i) => i.equipped || i.active);
  return (
    <section className="hero panel">
      <div className="identity">
        <div className="medallion">
          <Crest large />
        </div>
        <div>
          <div className="eyebrow">{c ? "Level " + c.level : "Legacy"}</div>
          <strong>{c?.role ?? "Adventurer"}</strong>
          <small>{[c?.race, c?.alignment].filter(Boolean).join(" · ")}</small>
        </div>
      </div>
      <div className="vitals">
        <Meter label="Health" value={p.hp} total={p.maxHp} color="hp" />
        {p.maxMp > 0 && (
          <Meter label="Mana" value={p.mp} total={p.maxMp} color="mp" />
        )}
        <div className="twocol">
          <span>
            <Shield /> AC <b>{p.ac}</b>
          </span>
          <span>
            <Coins />
            Gold <b>{p.gold}</b>
          </span>
        </div>
        <div className="between">
          <small>Nutrition</small>
          <code>{p.hunger}</code>
        </div>
        {c && (
          <div className="between">
            <small>Experience</small>
            <code>{c.xp} XP</code>
          </div>
        )}
        {p.shopDebt > 0 && (
          <div className="between warn">
            Shop debt <code>{p.shopDebt}g</code>
          </div>
        )}
        {effects.length > 0 && (
          <div className="warn">{effects.join(" · ")}</div>
        )}
      </div>
      {c?.attributes && (
        <div className="attributes">
          {Object.entries(c.attributes).map(([key, n]) => (
            <span key={key}>
              {key.slice(0, 3).toUpperCase()} <b>{n}</b>
            </span>
          ))}
        </div>
      )}
      <div className="gear">
        <h2>
          <Sword />
          Equipment
        </h2>
        {equipment.map((i) => (
          <div key={i.letter}>
            <small>{i.equipped || "Active"}</small>
            <strong>
              {i.name} {bonus(i)}
            </strong>
          </div>
        ))}
        {!equipment.length && <small>Nothing equipped</small>}
      </div>
      {c && (
        <details>
          <summary>Skills</summary>
          {c.skills.map((s) => (
            <div className="between" key={s.category}>
              <small>{s.category}</small>
              <code>
                {s.rank} {s.ready ? "↑" : s.practice}
              </code>
            </div>
          ))}
        </details>
      )}
    </section>
  );
}
const bonus = (i: Row) =>
  i.facts?.bonus == null ? "" : (i.facts.bonus >= 0 ? "+" : "") + i.facts.bonus;
function traits(i: Row) {
  const f = i.facts;
  return [
    f?.buc ?? (f ? "BUC?" : null),
    bonus(i),
    f?.uses != null ? f.uses + " uses" : null,
    f?.erosion ? "Eroded " + f.erosion : null,
    i.equipped,
    i.active && "Active",
    i.locked && "Locked",
    i.count ? i.count + " inside" : null,
    f?.bill &&
      "Unpaid " +
        f.bill.unit_price * i.quantity +
        "g " +
        f.bill.origin.branch +
        " " +
        f.bill.origin.depth,
  ]
    .filter(Boolean)
    .join(" · ");
}
const icon = (i: Row) =>
  i.container ? (
    <PackageOpen />
  ) : i.glyph === "!" ? (
    <Droplet />
  ) : i.glyph === ")" ? (
    <Sword />
  ) : i.glyph === "[" ? (
    <Shield />
  ) : i.glyph === "?" ? (
    <ScrollText />
  ) : i.glyph === "/" ? (
    <WandSparkles />
  ) : (
    <Backpack />
  );
export function rowLabel(v: View, action: Action) {
  if (action.kind === "Pray") return v.prayer;
  const c = v.contents.find((i) => i.takeActionId === action.actionId);
  return c ? action.label + " · " + traits(c) : action.label;
}
export const tabs = ["Pack", "Actions", "Spells", "AI"] as const;
export type Tab = (typeof tabs)[number];
export function matchesSearch(s: string, query: string): boolean {
  const term = query.trim().toLowerCase();
  // Match complete status words so "cursed" does not select "uncursed".
  return /^(?:blessed|uncursed|cursed)$/.test(term)
    ? s
        .toLowerCase()
        .split(/[^a-z]+/)
        .includes(term)
    : s.toLowerCase().includes(term);
}

export function Panel({
  v,
  tab,
  select,
  submit,
  detail,
}: {
  v: View;
  tab: Tab;
  select: (t: Tab) => void;
  submit: (a: Action) => void;
  detail: (i: Row) => void;
}) {
  const [query, search] = useState(""),
    [sort, order] = useState("pack");
  const filter = (s: string) => matchesSearch(s, query);
  const sortRows = (rows: Row[]) =>
    rows
      .filter((i) =>
        filter([i.container, i.letter, i.name, traits(i)].join(" ")),
      )
      .sort((a, b) =>
        sort === "name"
          ? a.name.localeCompare(b.name)
          : sort === "status"
            ? traits(a).localeCompare(traits(b))
            : sort === "reverse"
              ? traits(b).localeCompare(traits(a))
              : 0,
      );
  const actions = new Map(v.actions.map((a) => [a.actionId, a]));
  const inventory = sortRows(v.inventory),
    contents = sortRows(v.contents);
  const c = v.hud.campaign;
  function row(i: Row) {
    const take = i.takeActionId ? actions.get(i.takeActionId) : undefined;
    return (
      <button
        key={
          i.container
            ? (i.takeActionId ?? i.container + i.name + traits(i))
            : i.letter
        }
        data-item={i.letter}
        data-content={i.container ? i.facts?.buc : undefined}
        className={"row " + (i.facts?.buc || "")}
        disabled={!!i.container && !take}
        onClick={() => {
          if (take) submit(take);
          else if (!i.container) detail(i);
        }}
      >
        <div className="glyph">{icon(i)}</div>
        <div>
          <strong>
            {i.container ? "Take " : ""}
            {i.name}
            {i.quantity > 1 ? " ×" + i.quantity : ""}
          </strong>
          <small>{[i.container, traits(i)].filter(Boolean).join(" · ")}</small>
        </div>
        {i.letter ? <kbd>{i.letter}</kbd> : <ChevronRight />}
      </button>
    );
  }
  return (
    <aside className="panel inventory">
      <div className="nav">
        {tabs.map((name, i) => (
          <button
            key={name}
            aria-pressed={name === tab}
            onClick={() => {
              select(name);
              search("");
            }}
          >
            {[<Backpack />, <Terminal />, <BookOpen />, <Sparkles />][i]}
            {name}
          </button>
        ))}
      </div>
      {tab === "AI" ? (
        <div className="blank">
          <Sparkles />
          <h3>AI assistant is off</h3>
          <p>This run is local. No game data is sent to an external model.</p>
        </div>
      ) : (
        <>
          <div className="filters">
            <label>
              <Search />
              <input
                autoComplete="off"
                aria-label="Filter"
                placeholder={
                  tab === "Pack" ? "Find an item…" : "Filter actions…"
                }
                value={query}
                onChange={(e) => search(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key !== "Enter" || e.nativeEvent.isComposing) return;
                  e.preventDefault();
                  if (!e.repeat)
                    e.currentTarget
                      .closest(".inventory")
                      ?.querySelector<HTMLElement>(".list button:enabled")
                      ?.focus();
                }}
              />
              {query && (
                <button aria-label="Clear filter" onClick={() => search("")}>
                  <X />
                </button>
              )}
            </label>
            {tab === "Pack" && (
              <label className="sort">
                <ArrowDownUp />
                <select
                  aria-label="Sort items"
                  value={sort}
                  onChange={(e) => order(e.target.value)}
                >
                  <option value="pack">Slot</option>
                  <option value="name">Name</option>
                  <option value="status">State ↑</option>
                  <option value="reverse">State ↓</option>
                </select>
              </label>
            )}
          </div>
          <div className="list">
            {tab === "Pack" ? (
              <>
                {v.contents.length > 0 && (
                  <section aria-label="Container contents">
                    <h3>
                      Contents <span>{contents.length}</span>
                    </h3>
                    {contents.map(row)}
                  </section>
                )}
                <h3>
                  Inventory <span>{inventory.length}</span>
                </h3>
                {inventory.map(row)}
                {!inventory.length && !contents.length && (
                  <p className="blank">No items found</p>
                )}
              </>
            ) : (
              <>
                {tab === "Spells" && (
                  <div className="spells">
                    <h3>Spell failure</h3>
                    {c?.spellFailureRates.map(([name, rate]) => (
                      <div className="between" key={name}>
                        {name} <code>{rate}%</code>
                      </div>
                    ))}
                  </div>
                )}
                <h3>{tab === "Actions" ? "Available commands" : "Cast now"}</h3>
                {tab === "Actions" &&
                  !v.actions.some((a) => a.kind === "Pray") &&
                  filter(v.prayer) && (
                    <button className="line" disabled>
                      {v.prayer}
                    </button>
                  )}
                {v.actions
                  .filter(
                    (a) =>
                      (tab === "Actions" || a.kind === "Cast") &&
                      filter(rowLabel(v, a)),
                  )
                  .map((a) => (
                    <button
                      className="line"
                      key={a.actionId}
                      onClick={() => submit(a)}
                    >
                      {rowLabel(v, a)}
                      <ChevronRight />
                    </button>
                  ))}
              </>
            )}
          </div>
          {tab === "Pack" && (
            <div className="capacity">
              <span>
                <Backpack /> {v.inventory.length} slots
              </span>
              {c && (
                <span>
                  {c.carriedWeight} / {c.carryingCapacity} wt
                </span>
              )}
            </div>
          )}
        </>
      )}
    </aside>
  );
}
export function Legend() {
  return (
    <div className="legend">
      <span>
        <b>@</b> You
      </span>
      <span>
        <b>·</b> Floor
      </span>
      <span>
        <b>#</b> Passage
      </span>
      <span>
        <b>+</b> Door
      </span>
      <span>
        <b>&gt;</b> Stairs
      </span>
      <CircleHelp />
    </div>
  );
}
