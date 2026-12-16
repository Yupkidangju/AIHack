import { useEffect, useLayoutEffect, useState, useRef } from "react";
import { Crosshair, Minus, Plus, ScanEye, Map as MapIcon } from "lucide-react";
import { steps, moveKey, type Pos, type MapData, type Level } from "./client";

const same = (a: Pos, b: Pos) => a.x === b.x && a.y === b.y;
const key = (p: Pos) => p.x + "," + p.y;
function description(map: MapData, pos: Pos) {
  const cell = map.tiles.find((t) => same(t.pos, pos));
  const type = cell?.tile;
  const tile =
    cell?.glyph === "#"
      ? "Corridor"
      : typeof type === "string"
        ? type
        : type
          ? Object.entries(type).flat().join(" ")
          : "Unexplored";
  const here = map.entities
    .filter((e) => same(e.pos, pos))
    .map((e) =>
      [
        e.name,
        e.faction,
        e.hp == null ? "" : e.hp + " HP",
        e.facts?.buc ?? "",
        e.facts?.bill ? e.facts.bill.unit_price + "g each" : "",
      ]
        .filter(Boolean)
        .join(" · "),
    );
  return [
    same(pos, map.player) ? "You" : null,
    ...here,
    tile,
    cell?.engraving,
    cell && !cell.visible ? "Remembered" : null,
  ]
    .filter(Boolean)
    .join(" · ");
}
type Props = {
  map: MapData;
  level: Level;
  motionClick: (pos: Pos | null, dir?: string) => boolean;
  move: (direction: string) => void;
  looking: boolean;
  setLooking: (b: boolean) => void;
};
export default function Dungeon({
  map,
  level,
  move,
  motionClick,
  looking,
  setLooking,
}: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [zoom, change] = useState(() =>
    Math.max(50, Math.min(200, Number(localStorage.getItem("scale")) || 100)),
  );
  const [box, resize] = useState([0, 0, 1]);
  const [hover, point] = useState<Pos | null>(null);
  const [cursor, inspect] = useState(map.player);
  const focus = looking ? cursor : map.player,
    cell = Math.round((29 * zoom) / 100);
  const [w, h, dpr] = box;
  const left = Math.round((w - cell) / 2) - focus.x * cell,
    top = Math.round((h - cell) / 2) - focus.y * cell;
  const scale = (level: number) => {
    const z = Math.max(50, Math.min(200, level));
    change(z);
    localStorage.setItem("scale", String(z));
  };
  useEffect(() => {
    inspect(map.player);
    point(null);
  }, [map]);
  useEffect(() => {
    if (looking) canvas.current?.focus();
  }, [looking]);
  useLayoutEffect(() => {
    const el = canvas.current!;
    const update = () => {
      const b = el.getBoundingClientRect();
      resize([b.width, b.height, devicePixelRatio]);
    };
    const observer = new ResizeObserver(update);
    observer.observe(el);
    window.addEventListener("resize", update);
    update();
    return () => {
      observer.disconnect();
      window.removeEventListener("resize", update);
    };
  }, []);
  const at = (x: number, y: number): Pos => ({
    x: Math.floor((x - left) / cell),
    y: Math.floor((y - top) / cell),
  });
  const valid = (p: Pos) =>
    p.x >= 0 && p.y >= 0 && p.x < map.width && p.y < map.height;
  const marked = looking ? cursor : hover;
  useLayoutEffect(() => {
    const el = canvas.current!,
      ctx = el.getContext("2d")!;
    el.width = Math.round(w * dpr);
    el.height = Math.round(h * dpr);
    ctx.scale(dpr, dpr);
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.font =
      "600 " + Math.floor(cell * 0.66) + "px 'IBM Plex Mono',monospace";
    const draw = (p: Pos, s: string, ink: string) => {
      ctx.fillStyle = ink;
      ctx.fillText(s, left + cell * (p.x + 0.5), top + cell * (p.y + 0.54));
    };
    const rect = (p: Pos, bg: string, inset = 1) => {
      ctx.fillStyle = bg;
      ctx.fillRect(
        left + p.x * cell + inset,
        top + p.y * cell + inset,
        cell - inset * 2,
        cell - inset * 2,
      );
    };
    const outline = (p: Pos, color: string) => {
      ctx.strokeStyle = color;
      ctx.strokeRect(
        left + p.x * cell + 0.5,
        top + p.y * cell + 0.5,
        cell - 1,
        cell - 1,
      );
    };
    const occupied = new Set([
      key(map.player),
      ...map.entities.map((e) => key(e.pos)),
    ]);
    for (const t of map.tiles) {
      const p = t.pos,
        x = left + p.x * cell,
        y = top + p.y * cell;
      if (x + cell < 0 || x > w || y + cell < 0 || y > h) continue;
      const wall = t.glyph === "|" || t.glyph === "-",
        path = t.glyph === "#";
      const base = wall ? "#3c5060" : path ? "#233745" : "#192a38";
      ctx.globalAlpha = t.visible ? 1 : 0.46;
      rect(p, base, 0.6);
      if (wall) {
        ctx.fillStyle = "#60788a";
        ctx.fillRect(x + 1, y + 1, cell - 2, 2);
        ctx.fillStyle = "#253644";
        ctx.fillRect(x + 1, y + cell - 4, cell - 2, 3);
      }
      if (!occupied.has(key(p))) {
        const ink = wall
          ? "#b0c2cc"
          : t.glyph === "."
            ? "#668296"
            : path
              ? "#8bb3c7"
              : t.glyph === "+"
                ? "#f1b565"
                : "#89dfdd";
        draw(p, t.glyph, ink);
      }
      ctx.globalAlpha = 1;
    }
    for (const item of [true, false])
      for (const e of map.entities) {
        if (e.item !== item || same(e.pos, map.player)) continue;
        const ink = item
          ? "#dbc1ff"
          : e.faction === "Pet"
            ? "#8fe2bb"
            : e.faction === "Hostile"
              ? "#ff8579"
              : e.faction
                ? "#8ccfff"
                : "#d6e6ee";
        rect(
          e.pos,
          item
            ? "#29283f"
            : e.faction === "Pet"
              ? "#1d403b"
              : e.faction === "Hostile"
                ? "#472a31"
                : "#203549",
        );
        draw(e.pos, e.glyph, ink);
      }
    ctx.shadowBlur = 15;
    ctx.shadowColor = "#f1bc625e";
    rect(map.player, "#f4ca7c", 1);
    ctx.shadowBlur = 0;
    draw(map.player, "@", "#17212a");
    if (marked && valid(marked)) outline(marked, "#fff3d6");
  }, [map, cell, w, h, dpr, left, top, marked]);
  function choose(p: Pos) {
    const dx = p.x - map.player.x,
      dy = p.y - map.player.y;
    const dir = Object.keys(steps).find(
      (k) => steps[k][0] === dx && steps[k][1] === dy,
    );
    if (motionClick(valid(p) ? p : null, dir) || !valid(p)) return;
    if (looking) {
      inspect(p);
      return;
    }
    if (!dx && !dy) return move("Wait");

    if (dir) move(dir);
    else {
      setLooking(true);
      inspect(p);
    }
  }
  const hot = marked || map.player;
  return (
    <section className="dungeon panel">
      <div className="panelhead">
        <h2>
          <MapIcon />
          {level.branch} <span className="floor">· Floor {level.depth}</span>
        </h2>
        <div className="tools">
          <button
            aria-label="Inspect map"
            title="Inspect (I)"
            aria-pressed={looking}
            onClick={() => setLooking(!looking)}
          >
            <ScanEye />
          </button>
          <button
            title="Center on player"
            aria-label="Center on player"
            onClick={() => {
              scale(100);
              setLooking(false);
              point(null);
              inspect(map.player);
            }}
          >
            <Crosshair />
          </button>
          <i />
          <button
            aria-label="Zoom out"
            disabled={zoom <= 50}
            onClick={() => scale(zoom - 25)}
          >
            <Minus />
          </button>
          <button
            className="percent"
            aria-label="Reset zoom"
            onClick={() => scale(100)}
          >
            {zoom}%
          </button>
          <button
            aria-label="Zoom in"
            disabled={zoom >= 200}
            onClick={() => scale(zoom + 25)}
          >
            <Plus />
          </button>
        </div>
      </div>
      <div className="cave">
        <canvas
          ref={canvas}
          tabIndex={0}
          role="application"
          aria-label="Dungeon map"
          aria-describedby="inspection"
          onKeyDown={(e) => {
            if (!looking) return;
            const dir = moveKey(e.nativeEvent);
            if (steps[dir]) {
              e.preventDefault();
              e.stopPropagation();
              const [dx, dy] = steps[dir],
                p = { x: cursor.x + dx, y: cursor.y + dy };
              if (valid(p)) inspect(p);
            }
            if (["Enter", "Escape"].includes(e.key)) {
              e.preventDefault();
              e.stopPropagation();
              setLooking(false);
              inspect(map.player);
              point(null);
            }
          }}
          onWheel={(e) => {
            if (e.ctrlKey) e.preventDefault();
            scale(zoom + (e.deltaY < 0 ? 25 : -25));
          }}
          onPointerMove={(e) => {
            const p = at(e.nativeEvent.offsetX, e.nativeEvent.offsetY);
            point(valid(p) ? p : null);
          }}
          onPointerLeave={() => point(null)}
          onClick={(e) => {
            if (e.detail <= 1)
              choose(at(e.nativeEvent.offsetX, e.nativeEvent.offsetY));
          }}
        />
        {marked && (
          <div
            role="tooltip"
            className="tooltip"
            style={{
              left: Math.max(
                4,
                Math.min(w - 225, left + marked.x * cell + cell + 6),
              ),
              top: Math.max(4, Math.min(h - 76, top + marked.y * cell - 8)),
            }}
          >
            {description(map, marked)}
          </div>
        )}
        {looking && (
          <span className="lookmode">
            Inspect · Arrows to pan · Esc to return
          </span>
        )}
      </div>
      <div className="mapfoot" id="inspection" aria-live="polite">
        <span>{description(map, hot)}</span>
        <code>
          {hot.x}, {hot.y}
        </code>
      </div>
    </section>
  );
}
