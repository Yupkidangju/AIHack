import { start } from "./host.mjs";
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
for (const [mode, actions] of [
  [
    "monk-counter",
    [
      ["Order", "amber potion"],
      ["Dip", /^Dip d .* in c /],
      ["Identify", /^Identify d /],
      ["Quaff", /^Quaff d /],
    ],
  ],
  [
    "mage-counter",
    [
      ["Order", "shield of reflection"],
      ["Wear", "shield of reflection"],
      ["TakeOff", "shield"],
    ],
  ],
  ["locked", [["Force", "East"]]],
  ["trap", [["Untrap", "West"]]],
  ["lamp", [["Rub", /^Inspect g /]]],
]) {
  test("gp12-" + mode, { timeout: 120000 }, async () => {
    const {
      page: p,
      shot,
      close,
      errors,
      saved,
    } = await start("gp12-" + mode, "gp12-" + mode);
    const key = (k) => p.keyboard.press(k);
    const btn = (name) => p.getByRole("button", { name, exact: true });
    const view = () =>
      p.evaluate(() =>
        window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }),
      );
    const input = p.getByLabel("Find command or target");
    async function load(confirm = false) {
      await btn("Load game").click();
      await btn(/Quick save/).click();
      if (confirm) await btn("Confirm load").click();
      await p.locator("canvas:focus").waitFor();
    }
    async function save() {
      await key("Shift+S");
      await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
      return readFileSync(saved);
    }
    try {
      await p.setViewportSize({ width: 640, height: 480 });
      await load();
      let n = Number((await view()).turn);
      for (const [page, match] of actions) {
        await key("Shift+Digit3");
        await input.fill(page);
        await input.press("Enter");
        await p.getByRole("dialog", { name: page, exact: true }).waitFor();
        const list = p.locator(".index-row button");
        const target = list.filter({ hasText: match });
        if ((await target.count()) !== 1)
          console.log(page, await list.allInnerTexts());
        if (page === "Order") {
          const text = await p.getByRole("dialog").innerText();
          assert.doesNotMatch(
            text,
            /PotionConfusion|potion of confusion|CAT-03|PotionHallucination/,
          );
          await shot(mode + "-order");
        }
        await target.click();
        await btn("Confirm selection").click();
        await p.locator("dialog").waitFor({ state: "hidden" });
        await p.locator("main[aria-busy=false]").waitFor();
        const v = await view();
        assert.equal(v.turn, String(++n));
        console.log(mode, page, n, v.view.log.slice(-3));
        await shot(mode + "-" + page);
        const raw = await save();
        const s = JSON.parse(raw);
        console.log(
          "checkpoint",
          mode,
          page,
          s.rng_state.draws,
          createHash("sha256").update(raw).digest("hex"),
        );
        if (page === "Dip") assert.ok(!s.world.hallucinating);
        if (page === "Quaff") assert.ok(s.world.hallucinating);
        if (page === "Rub")
          assert.ok(s.world.identified_items.includes("RingConflict"));
        if (page === "Wear") assert.ok(s.world.inventory.equipped_shield);
        if (page === "TakeOff") assert.ok(!s.world.inventory.equipped_shield);
        if (page === "Untrap")
          assert.ok(
            s.world.levels.levels[0].map.tiles.some(
              (t) => t.Disarmed === "SleepingGas",
            ),
          );
        if (page === "Force")
          assert.equal(s.world.levels.levels[0].map.tiles[414].Door, "Open");
      }
      const end = await view();
      const data = readFileSync(saved);
      await load(true);
      const restored = await view();
      assert.notEqual(restored.sessionId, end.sessionId);
      // 재개가 바뀌면 이전 선택 토큰은 폐기하고 공개 행동과 상태만 비교한다.
      const stripTokens = (v) => ({
        ...v,
        actions: v.actions.map(({ actionId, ...action }) => action),
      });
      const old = new Set(end.view.actions.map((a) => a.actionId));
      assert.ok(restored.view.actions.every((a) => !old.has(a.actionId)));
      assert.deepEqual(stripTokens(restored.view), stripTokens(end.view));
      assert.ok(data.equals(await save()));
      assert.deepEqual(errors, []);
    } catch (error) {
      await shot(mode + "-error");
      throw error;
    } finally {
      await close();
    }
  });
}
