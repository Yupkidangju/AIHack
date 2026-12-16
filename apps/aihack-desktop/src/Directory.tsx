import { useState, useRef, useLayoutEffect } from "react";
import type { BookPage, BookRow, PickRow } from "./client";
import { Modal } from "./Panels";

export function Directory({
  initial,
  pages,
  floor,
  close,
  execute,
  edit,
  maxPicks,
}: {
  maxPicks: number;
  initial?: string;
  pages: BookPage[];
  floor: boolean;
  close: () => void;
  execute: (picks: PickRow[]) => void;
  edit: (spec: string) => void;
}) {
  const [page, select] = useState<BookPage | undefined>(
    pages.find((p) => p.name === (floor ? "Underfoot" : initial)),
  );
  const [editing, setEditing] = useState<BookRow>();
  const [draft, write] = useState("");
  const [text, search] = useState("");
  const [chosen, mark] = useState<PickRow[]>([]);
  const [reverse, flip] = useState(false);
  const input = useRef<HTMLInputElement>(null);
  useLayoutEffect(() => {
    input.current?.focus();
  }, [page]);
  const go = (p?: BookPage) => {
    mark([]);
    search("");
    flip(false);
    select(p);
  };
  const query = text.trim().replace(/^#/, "").toLowerCase();
  const matches = (s: string) =>
    query.split(/\s+/).every((q) => s.toLowerCase().includes(q));
  const rank = (p: BookPage) =>
    p.name.toLowerCase() === query
      ? 0
      : p.keys.split(" ").includes(text.trim())
        ? 1
        : p.keys.toLowerCase().split(" ").includes(query)
          ? 2
          : 3;
  const visible = pages
    .filter((p) =>
      matches(
        [
          p.name,
          p.keys,
          p.help,
          p.name === "Unavailable" ? p.rows.map((r) => r.label).join(" ") : "",
        ].join(" "),
      ),
    )
    .sort((a, b) => rank(a) - rank(b));
  const rows =
    page?.rows.filter((row) => {
      const label = row.label.toLowerCase();
      return query
        .split(/\s+/)
        .every((word) =>
          /^(?:cursed|uncursed|blessed|buc\?)$/.test(word)
            ? row.buc?.toLowerCase() === word
            : label.includes(word),
        );
    }) ?? [];
  if (reverse) rows.reverse();
  const pick = (r: BookRow) => ({
    token: r.token!,
    amount: r.limit,
    ...(r.letter ? { letter: "" } : {}),
  });
  const update = (token: string, patch: Partial<PickRow>) =>
    mark(chosen.map((c) => (c.token === token ? { ...c, ...patch } : c)));
  const checked = (r: BookRow) => chosen.find((c) => c.token === r.token);
  function toggle(row: BookRow) {
    if (row.editor) {
      write(row.editor.value ?? "");
      setEditing(row);
      return;
    }
    if (checked(row)) mark(chosen.filter((c) => c.token !== row.token));
    else if (!page?.bulk) mark([pick(row)]);
    else if (chosen.length < maxPicks) mark([...chosen, pick(row)]);
  }
  const valid =
    rows.length > 0 &&
    chosen.length > 0 &&
    chosen.every((c) => {
      const r = page?.rows.find((x) => x.token === c.token);
      return (
        r &&
        Number.isInteger(c.amount) &&
        c.amount > 0 &&
        c.amount <= r.limit &&
        (!r.letter || /^[a-zA-Z]$/.test(c.letter ?? ""))
      );
    });
  const actionable = rows.filter((r) => r.token || r.editor);
  if (editing?.editor) {
    const { token, hint, value } = editing.editor;
    const apply = () => edit(token + "/" + draft);
    return (
      <Modal key="journal" title={page!.name} close={close}>
        <div className="dialogbody">
          <p>{editing.label}</p>
          <p>{hint}</p>
          {value !== null && (
            <input
              data-initial
              aria-label="Entry"
              autoComplete="off"
              spellCheck={false}
              value={draft}
              onChange={(e) => write(e.target.value)}
              onKeyDown={(e) => {
                if (
                  e.key === "Enter" &&
                  !e.repeat &&
                  !e.nativeEvent.isComposing
                ) {
                  e.preventDefault();
                  apply();
                }
              }}
            />
          )}
          <button
            className="primary"
            data-initial={value === null ? true : undefined}
            onClick={apply}
          >
            Apply
          </button>
          <button onClick={close}>Cancel</button>
        </div>
      </Modal>
    );
  }
  return (
    <Modal title={page?.name ?? "Command directory"} close={close}>
      <div className="directory">
        <div className="index-tools">
          {page && <button onClick={() => go()}>← Index</button>}
          <input
            data-initial
            ref={input}
            aria-label="Find command or target"
            placeholder={
              page ? "Filter targets or details" : "Command, alias or key"
            }
            value={text}
            onChange={(e) => search(e.target.value)}
            onKeyDown={(e) => {
              if (e.key !== "Enter" || e.nativeEvent.isComposing) return;
              e.preventDefault();
              if (e.repeat) return;
              if (!page) {
                const p =
                  visible.find((p) => p.name.toLowerCase() === query) ||
                  visible[0];
                if (p) go(p);
              } else if (actionable.length === 1) toggle(actionable[0]);
            }}
          />
          {page && <button onClick={() => flip(!reverse)}>Reverse</button>}
        </div>
        {page && <p>{page.help}</p>}
        {page?.bulk && (
          <div className="index-tools">
            <button
              disabled={!actionable.length || actionable.length > maxPicks}
              onClick={() => mark(actionable.map(pick))}
            >
              Select listed
            </button>
            <button
              disabled={actionable.length > maxPicks}
              onClick={() =>
                mark(actionable.filter((r) => !checked(r)).map(pick))
              }
            >
              Invert
            </button>
            <button onClick={() => mark([])}>Clear</button>
            <small>Up to {maxPicks}</small>
          </div>
        )}
        <div className="index-list" key={page?.name ?? "index"}>
          {!page &&
            visible.map((p) => (
              <button key={p.name} className="line" onClick={() => go(p)}>
                <span>
                  <strong>{p.name}</strong> <small>{p.keys}</small>
                  <br />
                  {p.help}
                </span>
                <span className="index-count">
                  {p.name === "Unavailable"
                    ? "Unsupported"
                    : p.rows.length || "Not now"}
                </span>
              </button>
            ))}
          {page &&
            rows.map((r, i) => {
              const c = checked(r);
              if (r.editor)
                return (
                  <div className="index-row" key={r.editor.token}>
                    <button className="line" onClick={() => toggle(r)}>
                      {r.label}
                    </button>
                  </div>
                );
              if (!r.token)
                return (
                  <div key={i} className="index-info">
                    {r.label}
                  </div>
                );
              return (
                <div className="index-row" key={r.token}>
                  <button
                    className="line"
                    aria-pressed={!!c}
                    disabled={!!page.bulk && !c && chosen.length === maxPicks}
                    onClick={() => toggle(r)}
                  >
                    {r.label}
                  </button>
                  {c && r.limit > 1 && (
                    <input
                      type="number"
                      aria-label={"Quantity " + r.label}
                      min={1}
                      max={r.limit}
                      value={c.amount || ""}
                      onChange={(e) =>
                        update(c.token, { amount: Number(e.target.value) })
                      }
                    />
                  )}
                  {c && r.letter && (
                    <input
                      aria-label="Destination letter"
                      maxLength={1}
                      value={c.letter}
                      onChange={(e) =>
                        update(c.token, { letter: e.target.value })
                      }
                    />
                  )}
                </div>
              );
            })}
          {!(page ? rows : visible).length && (
            <p>
              {text
                ? "No matches."
                : "Not available in this state. Check the requirement above."}
            </p>
          )}
        </div>
        {page?.rows.some((r) => r.token) && (
          <div className="index-tools">
            <small>
              {chosen.length} selected ·{" "}
              {
                chosen.filter((c) => !rows.some((r) => r.token === c.token))
                  .length
              }{" "}
              hidden
            </small>
            <button
              className="primary"
              disabled={!valid}
              onClick={() => execute(chosen)}
            >
              Confirm selection
            </button>
          </div>
        )}
      </div>
    </Modal>
  );
}
