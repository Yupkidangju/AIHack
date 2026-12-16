import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { start } from "./host.mjs";
const button = (p, name) =>
  p.getByRole("button", {
    name:
      name === "Load game"
        ? /^Load game( L)?$/
        : name === "New game"
          ? /^New game( Enter)?$/
          : name,
    exact: true,
  });
const waitTurn = async (p, n) =>
  p.locator('main[data-turn="' + n + '"][aria-busy=false]').waitFor();
const press = async (p, key) => p.keyboard.press(key);
const load = async (p, prompt = false) => {
  await button(p, "Load game").click();
  await p.getByRole("button", { name: /Quick save/ }).click();
  await p.locator("canvas").waitFor({ state: "attached" });
  // 복원된 질문은 대화상자가, 일반 플레이는 다음 프레임에 지도가 포커스를 받는다.
  if (!prompt) await p.locator("canvas:focus").waitFor();
  await waitTurn(p, 0);
};
const play = (title, fixture, fn) =>
  test(title, { timeout: 100000 }, async () => {
    const ctx = await start(title, fixture);
    try {
      await fn(ctx);
      assert.deepEqual(ctx.errors, []);
    } catch (e) {
      console.log(e.message.slice(0, 280), ctx.errors);
      await ctx.shot(title + "-failed").catch(() => {});
      throw e;
    } finally {
      await ctx.close();
    }
  });
for (const [mode, buc, keyboard] of [
  ["original", "Cursed", false],
  ["original", "Blessed", true],
  ["sorted", "Cursed", true],
  ["sorted", "Blessed", false],
  ["filtered", "Blessed", true],
  ["filtered", "Cursed", false],
  ["original", "Blessed", false],
  ["original", "Cursed", true],
  ["sorted", "Blessed", true],
  ["sorted", "Cursed", false],
  ["filtered", "Cursed", true],
  ["filtered", "Blessed", false],
]) {
  play(
    "loot-" + mode + "-" + buc + (keyboard ? "-key" : "-click"),
    "loot0",
    async ({ page: p, shot, saved }) => {
      const before = readFileSync(saved),
        other = buc === "Cursed" ? "Blessed" : "Cursed";
      await load(p);
      const rows = p.locator("[data-content]");
      assert.deepEqual(
        await rows.evaluateAll((els) => els.map((e) => e.dataset.content)),
        ["Cursed", "Blessed"],
      );
      if (mode !== "original") {
        await p.getByLabel("Sort items").selectOption("status");
        assert.deepEqual(
          await rows.evaluateAll((els) => els.map((e) => e.dataset.content)),
          ["Blessed", "Cursed"],
        );
      }
      if (mode === "filtered") {
        await p.getByLabel("Filter", { exact: true }).fill(buc);
        assert.equal(await rows.count(), 1);
        assert.equal(
          await p.locator("[data-item]").count(),
          0,
          "BUC filter must not treat Uncursed as Cursed",
        );
      }
      const chosen = p.locator('[data-content="' + buc + '"]');
      if (mode !== "original" && buc === "Blessed") await shot(mode);
      if (keyboard) {
        await p.getByLabel("Sort items").focus();
        for (
          let n = 0;
          n < 3 &&
          !(await chosen.evaluate((el) => el === document.activeElement));
          n++
        )
          await press(p, "Tab");
        assert.ok(await chosen.evaluate((el) => el === document.activeElement));
        await press(p, "Enter");
      } else await chosen.click();
      await waitTurn(p, 1);
      assert.deepEqual(readFileSync(saved), before);
      await p.getByLabel("Filter", { exact: true }).fill("");
      assert.equal(await rows.count(), 1);
      assert.equal(await rows.getAttribute("data-content"), other);
      const acquired = p.locator("[data-item=g]");
      assert.match(await acquired.innerText(), new RegExp(buc));
      await p.locator("canvas").focus();
      await press(p, "Shift+S");
      await p.getByText("Saved to quick slot.").waitFor();
      const after = JSON.parse(readFileSync(saved, "utf8"));
      assert.equal(after.turn, 1);
      assert.equal(after.rng_state.draws, 1);
      const picked = after.world.inventory.entries.find(
        (i) => i.letter === "g",
      );
      const expected = buc === "Blessed" ? 230 : 229;
      assert.equal(picked.item, expected);
      const remained = after.world.entities.entities.find(
        (e) => e.id === (expected === 230 ? 229 : 230),
      ).payload.Item;
      assert.equal(remained.buc, other);
      assert.equal(remained.location.InContainer.container, 228);
      console.log(
        mode,
        buc,
        keyboard ? "keyboard" : "click",
        "turn",
        after.turn,
        "draws",
        after.rng_state.draws,
      );
      await p.reload();
      await waitTurn(p, 1);
      assert.match(await acquired.innerText(), new RegExp(buc));
      assert.equal(await rows.getAttribute("data-content"), other);
    },
  );
}
play("journey", undefined, async ({ page: p, shot }) => {
  await button(p, "New game").waitFor();
  await shot("title");
  await press(p, "Enter");
  await p.getByLabel("Class").waitFor();
  assert.equal(await p.getByLabel("Class").locator("option").count(), 13);
  await shot("creation");
  await press(p, "F3");
  await press(p, "Enter");
  await waitTurn(p, 0);
  await p.locator("canvas").waitFor();
  await shot("playing");
  await press(p, "w");
  await press(p, "a");
  await waitTurn(p, 1);
  assert.match(await p.locator(".gear").innerText(), /long sword/i);
  assert.match(await p.locator("[data-item=a]").innerText(), /Uncursed.*\+0/);
  await press(p, "ArrowRight");
  await waitTurn(p, 2);
  await press(p, "Numpad6");
  await waitTurn(p, 3);
  await press(p, "l");
  await waitTurn(p, 4);
  assert.equal(await p.locator(".mapfoot code").innerText(), "11, 4");
  for (const [i, key] of [
    "ArrowRight",
    "ArrowRight",
    "ArrowDown",
    "ArrowUp",
    "ArrowLeft",
    "ArrowLeft",
  ].entries()) {
    await press(p, key);
    await waitTurn(p, 5 + i);
    if (i === 2) await shot("corridor");
  }
  await press(p, "Shift+M");
  await p.locator(".history").waitFor();
  assert.doesNotMatch(
    await p.locator(".history").innerText(),
    /EntityId|64,5|65,4/,
  );
  await press(p, "Escape");
  await button(p, "Inspect map").click();
  await press(p, "ArrowRight");
  assert.equal(await p.locator(".mapfoot code").innerText(), "12, 4");
  await press(p, "Escape");
  await waitTurn(p, 10);
  for (let i = 0; i < 4; i++) await button(p, "Zoom in").click();
  assert.equal(await button(p, "Reset zoom").innerText(), "200%");
  const canvas = p.locator("canvas");
  const b = await canvas.boundingBox();
  await canvas.click({ position: { x: b.width / 2 - 58, y: b.height / 2 } });
  await waitTurn(p, 11);
  assert.equal(await p.locator(".mapfoot code").innerText(), "10, 4");
  for (let i = 0; i < 6; i++) await button(p, "Zoom out").click();
  assert.equal(await button(p, "Reset zoom").innerText(), "50%");
  await p.setViewportSize({ width: 800, height: 600 });
  await button(p, "Character").click();
  await p.locator(".hero").waitFor();
  await button(p, "Kit").click();
  await button(p, "AI").click();
  await p.getByText("AI assistant is off").waitFor();
  await button(p, "Map").click();
  await shot("compact");
  assert.ok(
    await p.evaluate(
      () =>
        document.documentElement.scrollWidth <= innerWidth &&
        document.documentElement.scrollHeight <= innerHeight,
    ),
  );
  await button(p, "Reset zoom").click();
  await button(p, "Field guide").click();
  await press(p, "Escape");
  assert.ok(
    await button(p, "Field guide").evaluate(
      (el) => document.activeElement === el,
    ),
  );
  await p.reload();
  await waitTurn(p, 11);
  await button(p, "Return to title").click();
  await p
    .getByRole("dialog")
    .getByRole("button", { name: "Return to title" })
    .click();
  await button(p, "New game").waitFor();
  await press(p, "Enter");
  await press(p, "0");
  await waitTurn(p, 0);
  await button(p, "Character").click();
  await p.getByText("Adventurer", { exact: true }).waitFor();
});
for (const name of ["empty", "open"]) {
  play("prompt-" + name, name, async ({ page: p, saved, shot }) => {
    const original = readFileSync(saved);
    await load(p, true);
    await p.getByRole("dialog").waitFor();
    await shot(name);
    if (name === "empty") {
      await button(p, "Cancel").waitFor();
      await press(p, "Escape");
      await p.getByRole("dialog").waitFor({ state: "hidden" });
      await waitTurn(p, 0);
      await press(p, ".");
      await waitTurn(p, 1);
    } else {
      await button(p, "Open East").click();
      await waitTurn(p, 1);
      assert.equal(await p.locator(".mapfoot code").innerText(), "13, 5");
    }
    assert.deepEqual(readFileSync(saved), original);
  });
}
play("conflict", "loot0", async ({ page: p, saved }) => {
  await load(p);
  const foreign = Buffer.concat([readFileSync(saved), Buffer.from("\n")]);
  writeFileSync(saved, foreign);
  await press(p, "Shift+S");
  await p.getByText(/save changed in another window/i).waitFor();
  await press(p, ".");
  assert.equal(await p.locator("main").getAttribute("data-turn"), "0");
  await button(p, "Refresh session").click();
  await waitTurn(p, 0);
  assert.deepEqual(readFileSync(saved), foreign);
});

play("delay", undefined, async ({ page: p, shot }) => {
  await button(p, "New game").waitFor();
  await press(p, "Enter");
  await p.getByLabel("Class").waitFor();
  await press(p, "1");
  await waitTurn(p, 0);
  for (let i = 1; i <= 3; i++) {
    await press(p, "j");
    await waitTurn(p, i);
  }
  await p.getByText(/You · Corridor/).waitFor();
  await shot("passage");
  // Only delay delivery to the UI. The Rust host still runs the real command.
  await p.evaluate(() => {
    const direct = window.fetch.bind(window);
    window.submitted = 0;
    window.fetch = async (...args) => {
      const res = await direct(...args);
      if (String(args[0]).includes("game_submit")) {
        window.submitted++;
        await new Promise((r) => setTimeout(r, 11300));
      }
      return res;
    };
  });
  await press(p, ".");
  await p.locator("main[aria-busy=true]").waitFor();
  await press(p, "ArrowRight");
  await p.getByText(/reply is delayed/i).waitFor({ timeout: 15000 });
  await shot("delayed");
  await button(p, "Refresh session").click();
  await waitTurn(p, 4);
  await p.waitForTimeout(1700);
  assert.equal(await p.evaluate(() => window.submitted), 1);
  await waitTurn(p, 4);
  await p.reload();
  await waitTurn(p, 4);
});

// The fixed P6 input prefix drives the real window. Inspect only the public reply.
play("discovery", undefined, async ({ page: p, shot }) => {
  const snapshot = () =>
    p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
  await button(p, "New game").waitFor();
  await press(p, "Enter");
  await p.getByLabel("Class").waitFor();
  await press(p, "F3");
  await press(p, "1");
  await waitTurn(p, 0);
  const steps = readFileSync(
    new URL("../../../tests/fixtures/v04_p6/win.keys", import.meta.url),
    "utf8",
  )
    .trim()
    .split(/\r?\n/)
    .slice(0, 4);
  steps.push("109 Main2 lllllll");
  await p.locator("canvas:focus").waitFor();
  let expected = 0;
  for (const line of steps) {
    const [turn, level, keys] = line.split(" ");
    let selecting = false;
    for (const key of keys) {
      await press(p, key);
      // The previous frame can still report idle before the new action renders.
      if (!selecting && "weoq".includes(key)) {
        await p.getByRole("dialog").waitFor();
        selecting = true;
      } else {
        await waitTurn(p, ++expected);
        selecting = false;
      }
    }
    assert.equal(expected, Number(turn));
    await waitTurn(p, Number(turn));
    const r = await snapshot();
    assert.equal(r.view.level.branch + r.view.level.depth, level);
    if (turn === "78")
      assert.ok(!r.view.map.entities.some((e) => e.pos.x === 40));
  }
  const r = await snapshot();
  assert.equal(r.view.map.player.x, 40);
  assert.ok(r.view.map.entities.some((e) => e.name === "ruby ring"));
  await press(p, ",");
  await waitTurn(p, 110);
  const before = await snapshot(),
    hidden = before.view.inventory.find((i) => i.name === "ruby ring");
  assert.equal(hidden.identified, false);
  assert.doesNotMatch(
    JSON.stringify(before.view),
    /RingProtection|ring of protection|snapshot_hash|EntityId|rng_state|legal_actions/,
  );
  await shot("unknown");
  await press(p, "Shift+P");
  await press(p, hidden.letter);
  await waitTurn(p, 111);
  const after = await snapshot();
  const known = after.view.inventory.find((i) => i.letter === hidden.letter);
  assert.equal(known.name, "ring of protection");
  assert.equal(known.equipped, "LeftRing");
  await shot("identified");
  const stale = before.view.actions.find((a) => a.kind === "Wait");
  const error = await p.evaluate(
    async ({ sessionId, revision, nextRequestId, actionId }) =>
      window.__TAURI_INTERNALS__.invoke("game_submit", {
        header: {
          v: 1,
          sessionId,
          expectedRevision: revision,
          requestId: nextRequestId,
        },
        actionId,
        choice: null,
      }),
    {
      sessionId: after.sessionId,
      revision: after.revision,
      nextRequestId: after.nextRequestId,
      actionId: stale.actionId,
    },
  );
  assert.equal(error.errorCode, "InvalidChoice");
  assert.equal(error.turn, "111");
  console.log(
    "Public observation",
    hidden.name,
    "->",
    known.name,
    known.equipped,
    "stale",
    error.errorCode,
  );
});
