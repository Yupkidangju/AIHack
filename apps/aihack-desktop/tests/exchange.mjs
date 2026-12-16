import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import {
  readFileSync as read,
  writeFileSync as write,
  copyFileSync as copy,
  mkdtempSync,
  mkdirSync,
  existsSync,
  readdirSync,
} from "node:fs";
import { join } from "node:path";
import { start } from "./host.mjs";
const base = process.env.AIHACK_P9_CAPTURE,
  bin = process.env.AIHACK_P9_BIN;
const control = join(base, "control"),
  cases = join(base, "cases");
const sandbox = (name) => {
  const dir = mkdtempSync(join(base, name + "-"));
  write(join(dir, "p9-sandbox"), "");
  return dir;
};
const file = (dir) => join(dir, "quick-save.json");
function classic(dir, name, mode, keys) {
  console.log(name, mode, keys);
  execFileSync(
    join(bin, "debug/examples/p9_classic.exe"),
    [join(bin, "release/aihack.exe"), dir, mode, keys, name],
    { windowsHide: true, timeout: 90000 },
  );
  return read(join(dir, name + ".ansi"), "utf8");
}
function same(actual, expected) {
  assert.ok(
    read(actual).equals(read(expected)),
    actual + " differs from " + expected,
  );
}
const expected = (i) => join(control, i + ".json");
const view = (p) =>
  p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
function comparable(v) {
  const ids = v.actions.map((a) => a.actionId);
  assert.equal(new Set(ids).size, ids.length);
  return JSON.parse(
    JSON.stringify(v, (key, value) => {
      if ((key === "actionId" || key === "takeActionId") && value != null) {
        const index = ids.indexOf(value);
        assert.ok(index >= 0);
        return index;
      }
      return value;
    }),
  );
}
async function check(p, path) {
  const turn = JSON.parse(read(path + ".json")).turn;
  await p.locator('main[data-turn="' + turn + '"][aria-busy=false]').waitFor();
  const r = await view(p);
  assert.equal(Number(r.turn), turn);
  assert.deepEqual(
    comparable(r.view),
    comparable(JSON.parse(read(path + ".view"))),
  );
}
async function desktop(name, dir, run) {
  const {
    page: p,
    errors,
    close,
    shot,
  } = await start(name, undefined, undefined, dir);
  try {
    p.setDefaultTimeout(20000);
    await p.getByRole("button", { name: /^New game/ }).waitFor();
    await run(p, shot);
    assert.deepEqual(errors, []);
  } catch (e) {
    console.error(name, (await p.locator("main").innerText()).slice(-430));
    await shot(name + "-failure");
    throw e;
  } finally {
    await close();
  }
}
async function load(p) {
  await p.getByRole("button", { name: /^Load game/ }).click();
  await p.getByRole("button", { name: /Quick save/ }).click();
}
async function save(p) {
  await p.keyboard.press("Shift+S");
  await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
  await p.locator("main[aria-busy=false]").waitFor();
}
function replay(dir, fromSave) {
  const runtime = join(dir, "runtime");
  mkdirSync(runtime, { recursive: true });
  const trace = fromSave ? "tail.jsonl" : "full.jsonl";
  copy(join(control, trace), join(runtime, trace));
  const args = fromSave
    ? ["--load", "input.json"]
    : ["--role", "knight", "--seed", "42"];
  if (fromSave) copy(file(dir), join(runtime, "input.json"));
  const out = execFileSync(
    join(bin, "release/aihack-headless.exe"),
    [
      ...args,
      "--turns",
      "9",
      "--policy",
      "replay-file",
      "--replay-in",
      trace,
      "--save",
      "result.json",
    ],
    { cwd: dir, windowsHide: true, timeout: 60000 },
  );
  write(join(dir, "headless.log"), out);
  same(join(runtime, "result.json"), expected(9));
  if (fromSave) same(join(runtime, "input.json"), expected(8));
  console.log("replay", trace, "turn 9 OK");
}
const legs = [["w^wa"], ["l", "l", "l", "l", "l", "j", "Ku"], ["qe"]];
async function journey(order) {
  const dir = sandbox(order);
  let index = 0;
  for (const [leg, steps] of legs.entries()) {
    const name = order + leg;
    if (order[leg] === "C") {
      const ansi = classic(
        dir,
        name,
        leg ? "load" : "new",
        steps.join("S") + "S",
      );
      if (leg === 1) assert.match(ansi, /Action rejected/);
      for (let j = 0; j < steps.length; j++)
        same(join(dir, name + "-" + j + ".json"), expected(index++));
    } else
      await desktop(name, dir, async (p, shot) => {
        if (leg) await load(p);
        else {
          await p.keyboard.press("Enter");
          await p.getByLabel("Class").waitFor();
          await p.locator(".creation h1").click();
          await p.keyboard.press("F3");
          await p.keyboard.press("1");
        }
        await p.locator("canvas:focus").waitFor();
        if (leg) await check(p, join(control, String(index - 1)));
        for (const keys of steps) {
          console.log(name, index, keys);
          for (const k of keys) {
            await p.keyboard.press(
              { K: "Shift+K", "^": "Escape", l: "ArrowRight", j: "ArrowDown" }[
                k
              ] ?? k,
            );
            if ("Kwq".includes(k)) await p.locator("dialog").waitFor();
            if (k === "^")
              await p.locator("dialog").waitFor({ state: "hidden" });
          }
          if (keys === "Ku") await p.getByText(/Action rejected/).waitFor();
          await check(p, join(control, String(index)));
          if (keys === "Ku") {
            await shot(name + "-rejected");
            await p.reload();
            await p.locator("canvas:focus").waitFor();
            await check(p, join(control, String(index)));
          }
          await save(p);
          same(file(dir), expected(index));
          copy(file(dir), join(dir, name + "-" + index++ + ".json"));
        }
      });
    same(file(dir), expected(index - 1));
  }
  replay(dir, true);
  console.log(order, "9 checkpoints OK");
}
if (!process.argv[2] || process.argv[2] === "journey") {
  replay(sandbox("replay"), false);
  for (const order of ["CDC", "DCD"]) await journey(order);
}
async function compatibility() {
  const dir = sandbox("damaged");
  const names = readdirSync(cases)
    .filter((f) => f.endsWith(".input"))
    .map((f) => f.slice(0, -6));
  assert.deepEqual(names.sort(), [
    "distant",
    "duplicate",
    "landing",
    "private",
    "range",
    "terminal",
    "truncated",
    "v1",
    "v2",
    "v3",
  ]);
  const invalid = names.filter((n) => !existsSync(join(cases, n + ".json")));
  assert.deepEqual(invalid, [
    "distant",
    "duplicate",
    "private",
    "range",
    "truncated",
    "v2",
  ]);
  for (const name of invalid) {
    const input = join(cases, name + ".input");
    copy(input, file(dir));
    classic(dir, name, "broken", "^");
    same(file(dir), input);
  }
  await desktop("invalid", dir, async (p, shot) => {
    for (const name of invalid) {
      const input = join(cases, name + ".input");
      copy(input, file(dir));
      await p.reload();
      await p.getByRole("button", { name: /^New game/ }).waitFor();
      const before = await view(p);
      await load(p);
      await p.getByText(/damaged or unsupported/).waitFor();
      const after = await view(p);
      for (const k of ["turn", "sessionId", "revision", "view"])
        assert.deepEqual(after[k], before[k]);
      same(file(dir), input);
      if (name === "private") await shot("invalid");
      console.log(name, "rejected without changing title or file");
    }
  });
  for (const name of ["landing", "terminal", "v1", "v3"]) {
    const tmp = sandbox(name),
      path = join(cases, name),
      input = path + ".input";
    copy(input, file(tmp));
    const ansi = classic(tmp, name, "load", "M^S");
    assert.doesNotMatch(ansi, /64,5|30,5/);
    same(file(tmp), path + ".json");
    copy(input, file(tmp));
    await desktop(name, tmp, async (p, shot) => {
      await load(p);
      await p.locator("canvas:focus").waitFor();
      await check(p, path);
      same(file(tmp), input);
      await p.keyboard.press("Shift+M");
      const log = await p.locator(".history").innerText();
      assert.doesNotMatch(log, /64,5|30,5/);
      if (name === "landing") assert.match(log, /threw an item/);
      await shot("legacy-" + name);
      await p.keyboard.press("Escape");
      await save(p);
      same(file(tmp), path + ".json");
    });
    console.log(name, "Classic and Desktop OK");
  }
}
if (!process.argv[2] || process.argv[2] === "compat") await compatibility();
