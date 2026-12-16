import test from "node:test";
import assert from "node:assert/strict";
import { start } from "./host.mjs";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";
test("gp3-same-frame-pack-escape", async () => {
  const { page: p, errors, close } = await start("gp3-focus", "gp3");
  try {
    await p.setViewportSize({ width: 1100, height: 600 });
    await p.getByRole("button", { name: "Load game" }).click();
    await p.getByRole("button", { name: /Quick save/ }).click();
    await p.locator("canvas:focus").waitFor();
    // 두 키 사이에 다음 프레임이 끼어들지 않도록 같은 프레임에서 순서를 고정한다.
    const focus = await p.evaluate(
      () =>
        new Promise((resolve) =>
          requestAnimationFrame(async () => {
            const key = (key, code) =>
              document.activeElement.dispatchEvent(
                new KeyboardEvent("keydown", {
                  key,
                  code,
                  bubbles: true,
                  cancelable: true,
                }),
              );
            const active = () =>
              document.activeElement.getAttribute("aria-label") ??
              document.activeElement.tagName;
            key("i", "KeyI");
            await Promise.resolve();
            document.querySelector('[aria-label="Filter"]').focus();
            key("Escape", "Escape");
            const now = active();
            requestAnimationFrame(() => resolve([now, active()]));
          }),
        ),
    );
    assert.deepEqual(focus, ["Dungeon map", "Dungeon map"]);
    assert.equal(await p.locator("main").getAttribute("data-turn"), "0");
    assert.deepEqual(errors, []);
  } finally {
    await close();
  }
});

test("gp3-apply-here", async () => {
  const { page: p, errors, close } = await start("gp3-here", "gp3");
  const view = () =>
    p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
  try {
    await p.getByRole("button", { name: "Load game" }).click();
    await p.getByRole("button", { name: /Quick save/ }).click();
    await p.locator("canvas:focus").waitFor();
    const before = await view();
    await p.keyboard.press("a");
    await p.keyboard.press("n");
    const here = p
      .locator("dialog .line")
      .filter({ hasText: /skeleton key\s*\.$/i });
    assert.equal(await here.count(), 1);
    for (const k of ["5", "Numpad5"]) {
      await p.keyboard.press(k);
      await p.locator("main[aria-busy=false]").waitFor();
      assert.equal((await view()).turn, "0", "unexpected Apply from " + k);
      assert.equal(await here.count(), 1);
    }
    assert.deepEqual(await view(), before);
    await p.keyboard.press(".");
    await p.locator('main[aria-busy=false][data-turn="1"]').waitFor();
    const after = await view();
    assert.ok(
      after.view.log.some((line) =>
        line.toLowerCase().includes("skeleton key"),
      ),
      after.view.log.join("\n"),
    );
    await p.getByRole("button", { name: "Load game" }).click();
    await p.getByRole("button", { name: /Quick save/ }).click();
    await p.getByRole("button", { name: "Confirm load" }).click();
    await p.locator('main[aria-busy=false][data-turn="0"]').waitFor();
    await p.locator("canvas").click();
    await p.locator('main[aria-busy=false][data-turn="1"]').waitFor();
    const waited = await view();
    assert.deepEqual(waited.view.map.player, before.view.map.player);
    assert.match(waited.view.log.join("\n"), /wait \(turn 1\)/i);
    assert.deepEqual(errors, []);
  } finally {
    await close();
  }
});

test("gp3-takeoff", async () => {
  const { page: p, errors, close, saved } = await start("gp3-armor");
  const key = (k) => p.keyboard.press(k);
  const btn = (name) => p.getByRole("button", { name, exact: true });
  const ready = (n) =>
    p.locator('main[aria-busy=false][data-turn="' + n + '"]').waitFor();
  const hash = (file) =>
    createHash("sha256").update(readFileSync(file)).digest("hex");
  const pair = process.env.AIHACK_GP3_COMPARE;
  let expected = pair ? hash(join(pair, "TakeOff.json")) : undefined;
  try {
    await btn("New game").click();
    await p.getByLabel("Class").selectOption({ label: "Knight" });
    await p.locator(".creation h1").click();
    await key("F3");
    await btn(/Begin adventure/).click();
    await p.locator("canvas:focus").waitFor();
    await key("e");
    await key("b");
    await ready(1);
    await btn("Save game").click();
    await btn(/Alternate/).click();
    await p.getByText("Saved to alternate slot.", { exact: true }).waitFor();
    for (const mode of ["key", "row", "catalog"]) {
      if (mode !== "key") {
        await btn("Load game").click();
        await btn(/Alternate/).click();
        await btn("Confirm load").click();
        await ready(1);
      }
      if (mode === "key") {
        await key("x");
        await p.getByRole("dialog").waitFor();
        await ready(1);
        await key("b");
      } else {
        if (mode === "row") await p.locator("[data-item=b]").click();
        else await key("?");
        await p
          .getByRole("dialog")
          .getByRole("button", { name: /take off body armor/i })
          .click();
      }
      await ready(2);
      await key("Shift+S");
      await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
      expected ??= hash(saved);
      assert.equal(hash(saved), expected, mode);
      console.log(mode, expected);
    }
    assert.deepEqual(errors, []);
  } finally {
    await close();
  }
});
test("gp3-a66-cancel-after-resize", async () => {
  const { page: p, close, shot, errors } = await start("a66-focus", "gp3");
  const key = (k) => p.keyboard.press(k);
  const view = () =>
    p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
  const resize = (width) =>
    p.setViewportSize({ width, height: width === 1200 ? 800 : 600 });
  const row = p.locator("[data-item=n]");
  const dialog = p.getByRole("dialog");
  const settle = async () => {
    await p.evaluate(
      () =>
        new Promise((done) =>
          requestAnimationFrame(() => requestAnimationFrame(done)),
        ),
    );
    await p.locator("main[aria-busy=false]").waitFor();
  };
  try {
    await p.getByRole("button", { name: "Load game" }).click();
    await p.getByRole("button", { name: /Quick save/ }).click();
    await p.locator("canvas:focus").waitFor();
    const before = await view();
    const results = [];
    for (const [from, to] of [
      [1200, 1200],
      [1024, 1023],
      [1200, 800],
    ]) {
      for (const cancel of ["Escape", "Dismiss"]) {
        await resize(from);
        await row.click();
        await key("a");
        await dialog
          .getByText(/skeleton key East/i)
          .first()
          .waitFor();
        await p.keyboard.down("Numpad5");
        await resize(to);
        await settle();
        if (cancel === "Escape") await key(cancel);
        else await dialog.getByRole("button", { name: "Dismiss" }).click();
        await dialog.waitFor({ state: "hidden" });
        await settle();
        const focus = await p.evaluate(
          () =>
            document.activeElement.dataset.item ||
            document.activeElement.tagName,
        );
        console.log(from, to, cancel, focus);
        results.push(focus);
        if (cancel === "Escape") await shot("cancel-" + to);
        await p.keyboard.down("Numpad5");
        await p.keyboard.up("Numpad5");
        await settle();
        assert.deepEqual(await view(), before);
      }
    }
    assert.deepEqual(results, [
      "n",
      "n",
      "CANVAS",
      "CANVAS",
      "CANVAS",
      "CANVAS",
    ]);
    // 지도도 숨겨진 경우에는 현재 화면 탭이 키보드 복귀 지점이다.
    const tab = (name) => p.getByRole("button", { name, exact: true });
    await tab("Character").click();
    await resize(1200);
    await row.click();
    await key("a");
    await dialog
      .getByText(/skeleton key East/i)
      .first()
      .waitFor();
    await resize(800);
    await settle();
    await key("Escape");
    await dialog.waitFor({ state: "hidden" });
    await settle();
    assert.ok(
      await tab("Character").evaluate((el) => el === document.activeElement),
    );
    await key("Numpad5");
    await settle();
    assert.deepEqual(await view(), before);
    await tab("Map").click();
    await key("Numpad5");
    await p.locator('main[aria-busy=false][data-turn="1"]').waitFor();
    const after = await view();
    assert.equal(+after.nextRequestId, +before.nextRequestId + 1);
    assert.deepEqual(after.view.map.player, before.view.map.player);
    assert.deepEqual(errors, []);
  } finally {
    await close();
  }
});
