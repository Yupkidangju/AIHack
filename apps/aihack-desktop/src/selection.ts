import { shortcuts, type Action, type Row, type View } from "./client";

export type Choice = { key?: string; direction?: string } & (
  | { action: Action }
  | { label: string; next: Menu }
);
export type Menu = { title: string; rows: Choice[]; catalog?: boolean };

function groups(actions: Action[], by: (a: Action) => string) {
  const map = new Map<string, Action[]>();
  for (const a of actions) {
    const k = by(a);
    const group = map.get(k);
    if (group) group.push(a);
    else map.set(k, [a]);
  }
  return [...map];
}

const verb = (a: Action) =>
  a.kind === "Identify" ? "Read" : a.kind === "Wish" ? "Zap" : a.kind;
const numbered = (action: Action, i: number): Choice => ({
  action,
  key: "1234567890abcdefghijklmnopqrstuvwxyz"[i],
});

function directions(title: string, actions: Action[]): Menu {
  return {
    title: title + " · Choose direction",
    rows: actions.map((action) => ({
      action,
      direction: action.direction ?? undefined,
      key: action.direction ? undefined : ".",
    })),
  };
}

// 확정된 후보를 좁히기만 한다. 대상이 하나여도 명시적 선택 단계는 유지한다.
function fromItem(
  kind: string,
  key: string | undefined,
  label: string,
  group: Action[],
): Choice {
  const title = kind + " " + (group[0].letter ?? "0");
  const wishes = group.filter((a) => a.kind === "Wish");
  if (wishes.length)
    return {
      key,
      label,
      next: { title: "Make a wish", rows: wishes.map(numbered) },
    };
  const targets = group.filter((a) => a.targetKey);
  if (targets.length)
    return {
      key,
      label,
      next: {
        title:
          title + (kind === "Engrave" ? " · Choose text" : " · Choose target"),
        rows: targets.map((action) => ({ action, key: action.targetKey })),
      },
    };
  if (group.some((a) => a.direction))
    return { key, label, next: directions(title, group) };
  if (group.length > 1)
    return { key, label, next: { title, rows: group.map(numbered) } };
  return { key, action: group[0] };
}

export function itemMenu(v: View, item: Row): Menu {
  const actions = v.actions.filter(
    (a) => item.letter && a.letter === item.letter,
  );
  return {
    title: item.name,
    rows: groups(actions, verb).map(([kind, group]) =>
      fromItem(
        kind,
        Object.keys(shortcuts).find((k) => shortcuts[k] === kind),
        kind + " · " + item.name,
        group,
      ),
    ),
  };
}

export function commandMenu(v: View, kind: string): Menu | Action {
  const all = v.actions.filter((a) => verb(a) === kind);
  if (kind === "Cast") {
    const spells = groups(all, (a) => a.targetKey!).sort(([a], [b]) =>
      a.localeCompare(b),
    );
    return {
      title: "Cast · Choose spell",
      rows: spells.map(([key, group]) => {
        const label = group[0].spell!;
        return group[0].direction
          ? { key, label, next: directions(label, group) }
          : { key, action: group[0] };
      }),
    };
  }
  if (kind === "Engrave" || all.some((a) => a.letter)) {
    return {
      title: kind + " · Choose item",
      rows: groups(all, (a) => a.letter ?? "0").map(([key, group]) => {
        const name =
          v.inventory.find((i) => i.letter === key)?.name ?? "Fingers";
        return fromItem(kind, key, name, group);
      }),
    };
  }
  if (all.some((a) => a.direction)) return directions(kind, all);
  if (all.length === 1 && kind !== "Enhance") return all[0];
  return { title: kind, rows: all.map(numbered) };
}

// 전체 목록에서 자동 Read·Zap을 눌러도 지정 가능한 대상·소원을 건너뛰지 않는다.
export function catalogSelection(v: View, action: Action): Menu | Action {
  if (action.kind === "Read" || action.kind === "Zap") {
    const group = v.actions.filter(
      (a) =>
        a.letter === action.letter &&
        (a.kind === "Identify" || a.kind === "Wish"),
    );
    if (group.length) {
      const choice = fromItem(action.kind, undefined, action.label, group);
      if ("next" in choice) return choice.next;
    }
  }
  return action;
}
