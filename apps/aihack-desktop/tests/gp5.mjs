import { start } from "./host.mjs";
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync as read } from "node:fs";
import { join } from "node:path";

function play(name, run, fixture = name) {
  test("gp5-" + name, { timeout: 120000 }, async () => {
    const {
      page: p,
      shot,
      close,
      errors,
      saved,
    } = await start("gp5-" + name, "gp5-" + fixture);
    const btn = (name) => p.getByRole("button", { name, exact: true });
    const key = (k) => p.keyboard.press(k);
    const view = () =>
      p.evaluate(() =>
        window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }),
      );
    const turn = (n) =>
      p.locator('main[aria-busy=false][data-turn="' + n + '"]').waitFor();
    const save = async (n) => {
      await key("Shift+S");
      await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
      const bytes = read(saved);
      const data = JSON.parse(bytes);
      console.log(name, n, data.turn, data.rng_state, data.prayer_luck);
      if (process.env.AIHACK_GP5_COMPARE)
        assert.ok(
          bytes.equals(
            read(
              join(process.env.AIHACK_GP5_COMPARE, name + "-" + n + ".json"),
            ),
          ),
          "save mismatch " + n,
        );
    };
    const restore = async () => {
      const before = (await view()).view;
      await btn("Load game").click();
      await btn(/Quick save/).click();
      await btn("Confirm load").click();
      await p.getByText("Loaded quick slot.").waitFor();
      const after = (await view()).view;
      for (const path of [
        "hud",
        "prayer",
        "log",
        "map",
        "overload",
        "underfoot",
      ])
        assert.deepEqual(after[path], before[path]);
      await p.locator("canvas:focus").waitFor();
    };
    try {
      await p.setViewportSize({ width: 640, height: 480 });
      await btn("Load game").click();
      await btn(/Quick save/).click();
      await p.locator("canvas:focus").waitFor();
      await run({ p, key, view, turn, shot, save, restore, btn });
      assert.deepEqual(errors, []);
    } finally {
      await close();
    }
  });
}
play("danger", async ({ p, key, view, turn, shot, save, restore }) => {
  const before = await view();
  const text = await p.locator("main").innerText();
  console.log(text);
  await shot("danger");
  for (const word of [
    "Paralyzed 2",
    "Poison 3",
    "Weak",
    "Confused 4",
    "wrath risk: 80",
    "160/140",
    "long sword",
  ])
    assert.ok(text.includes(word), word);
  await key("p");
  assert.deepEqual(await view(), before);
  await key(".");
  await turn(1);
  await save(1);
  await restore();
  assert.match(await p.locator("main").innerText(), /Paralyzed 1/);
  await key(".");
  await turn(2);
  assert.doesNotMatch(await p.locator("main").innerText(), /Paralyzed 1/);
});
play("heavy", async ({ p, key, view, turn, shot, save, restore }) => {
  await turn(37);
  await key("p");
  await turn(38);
  const prayed = await view();
  assert.match(prayed.view.prayer, /19.*99/);
  assert.match(prayed.view.log.join(" "), /luck \+1/);
  await key("p");
  await p.locator(".notice").filter({ hasText: "19" }).waitFor();
  assert.deepEqual(await view(), prayed);
  for (let n = 39; n <= 57; n++) {
    await key(".");
    await turn(n);
  }
  assert.match(await p.locator(".prayer").innerText(), /ready.*risk.*80/);
  assert.match(await p.locator(".overloaded").innerText(), /160\/140/);
  await shot("ready");
  await save(57);
  await restore();
  await key("p");
  await turn(58);
  const result = (await view()).view;
  assert.equal(result.hud.player.hp, 20);
  assert.equal(result.hud.campaign.godAnger, 1);
  await save(58);
  await restore();
  await key("Shift+M");
  const log = await p.locator(".history").innerText();
  assert.match(log, /7 damage/);
  assert.match(log, /luck -1/);
  await shot("wrath");
});

// 창의 실제 레이아웃과 키 입력 결과를 비교한다. DOM에 남아 있는 것만으로는 보임을 보장하지 않는다.
async function settle(p) {
  await p.evaluate(
    () =>
      new Promise((done) =>
        requestAnimationFrame(() => requestAnimationFrame(done)),
      ),
  );
  await p.locator("main[aria-busy=false]").waitFor();
}
for (const entry of ["tab", "click"]) {
  play(
    "long-" + entry,
    async ({ p, key, view, turn, shot }) => {
      const strip = p.getByLabel("Current conditions");
      const canvas = p.locator("canvas");
      const state = async (tag) => {
        await settle(p);
        const result = await strip.evaluate((el) => ({
          focused: el === document.activeElement,
          x: el.scrollLeft,
          max: el.scrollWidth - el.clientWidth,
        }));
        const g = await view();
        console.log(
          entry,
          tag,
          result,
          g.turn,
          g.revision,
          g.nextRequestId,
          g.view.map.player,
          g.view.hud.player.hp,
        );
        return result;
      };
      const before = await view();
      if (entry === "tab") {
        for (
          let n = 0;
          n < 24 && !(await p.locator(".conditions:focus").count());
          n++
        )
          await key("Tab");
      } else await strip.click();
      const initial = await state("before");
      assert.ok(initial.focused && initial.max > 0);
      await p.keyboard.down("ArrowRight");
      const right = await state("right");
      await shot(entry + "-right");
      assert.deepEqual((await view()).turn, before.turn);
      assert.ok(right.focused && right.x > initial.x);
      await p.keyboard.down("ArrowRight");
      const repeat = await state("repeat");
      assert.ok(repeat.x > right.x);
      await p.keyboard.up("ArrowRight");
      await key("End");
      const end = await state("end");
      assert.ok(Math.abs(end.x - end.max) <= 1);
      await shot(entry + "-end");
      await key("ArrowLeft");
      assert.ok((await state("left")).x < end.x);
      await key("Home");
      assert.equal((await state("home")).x, 0);
      for (const k of [
        "PageDown",
        "PageUp",
        "ArrowUp",
        "ArrowDown",
        "h",
        "l",
        "Numpad6",
        "Numpad5",
        ".",
      ])
        await key(k);
      await p.setViewportSize({ width: 1200, height: 800 });
      await settle(p);
      await key("ArrowRight");
      await p.setViewportSize({ width: 640, height: 480 });
      assert.ok((await state("resize")).focused);
      await p.keyboard.down("ArrowRight");
      if (entry === "tab") {
        for (
          let i = 0;
          i < 24 && !(await p.locator("canvas:focus").count());
          i++
        )
          await key("Shift+Tab");
      } else await key("Escape");
      await p.locator("canvas:focus").waitFor();
      await p.keyboard.down("ArrowRight");
      await p.keyboard.up("ArrowRight");
      await settle(p);
      assert.deepEqual(await view(), before);
      await key("ArrowRight");
      await turn(1);
      const after = await view();
      assert.equal(+after.nextRequestId, +before.nextRequestId + 1);
      assert.equal(after.view.hud.player.hp, 7);
      assert.deepEqual(after.view.map.player, { x: 9, y: 3 });
    },
    "long",
  );
}
for (const [name, hp, expected] of [
  ["burst", 21, ["luck -1", "7 damage"]],
  ["low", 5, ["luck -1", "7 damage"]],
  ["cap", 28, ["luck unchanged"]],
]) {
  play(name, async ({ p, key, view, turn, shot }) => {
    await key("p");
    await turn(1);
    await settle(p);
    const v = (await view()).view;
    assert.equal(v.hud.player.hp, hp);
    const feed = await p.locator(".feed").evaluate((el) => {
      const box = el.getBoundingClientRect();
      return [...el.children].map((row) => {
        const r = document.createRange();
        r.selectNodeContents(row);
        const b = r.getBoundingClientRect();
        return {
          text: row.innerText,
          visible: b.top >= box.top - 1 && b.bottom <= box.bottom + 1,
        };
      });
    });
    console.log(name, feed);
    await shot(name + "-feed");
    await key("Shift+M");
    const history = await p.locator(".history").innerText();
    await shot(name + "-history");
    for (const result of expected) {
      assert.ok(history.includes(result));
      assert.ok(
        feed.some((row) => row.visible && row.text.includes(result)),
        result,
      );
    }
    for (const msg of v.log.filter((l) => !l.startsWith(". turn")))
      assert.ok(
        feed.some((row) => row.text === msg),
        msg,
      );
  });
}
