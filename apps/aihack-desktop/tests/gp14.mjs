// GP14_CAPTURE로 수집한 Rust 사전 결과와 실제 WebView2 저장을 대조한다.
import { start } from "./host.mjs";
import { join, resolve } from "node:path";
import { readFileSync, mkdtempSync, copyFileSync } from "node:fs";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
const root = resolve(process.argv[2]);
for (const [name, steps, output] of [
  ["jump", [["Jump", "10,4"]]],
  ["teleport", [["Teleport", "10,4"]]],
  [
    "sit",
    [
      ["Sit", "Rest here"],
      ["Wipe", "Clean"],
    ],
  ],
  [
    "ride",
    [
      ["Ride", "Mount pony"],
      ["Ride", "Dismount"],
    ],
  ],
  ["shop", [["Ride", "Order"]]],
  ["howl", [["Monster", "Wolf howl"]]],
  ["adjacent", [["Turn", "demilich"]], "resisted"],
]) {
  const src = join(root, output ? "natural" : "cases"),
    dir = mkdtempSync(join(root, "desktop-" + name + "-"));
  copyFileSync(join(src, name + ".json"), join(dir, "quick-save.json"));
  const {
    page: p,
    shot,
    saved,
    close,
    errors,
  } = await start("gp14-" + name, undefined, undefined, dir);
  const key = (k) => p.keyboard.press(k),
    btn = (name) => p.getByRole("button", { name, exact: true });
  const view = () =>
    p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
  async function load(again) {
    await btn("Load game").click();
    await btn(/Quick save/).click();
    if (again) await btn("Confirm load").click();
    await p.locator("canvas:focus").waitFor();
  }
  try {
    await p.setViewportSize({ width: 640, height: 480 });
    await load(false);
    for (const [page, needle] of steps) {
      if (needle === "Dismount") {
        await key("ArrowRight");
        await p.locator("main[data-turn='2'][aria-busy=false]").waitFor();
      }
      const prev = await view();
      const open = async () => {
        await key("Shift+Digit3");
        const input = p.getByLabel("Find command or target");
        await input.fill(page);
        await input.press("Enter");
        await p.getByRole("dialog", { name: page, exact: true }).waitFor();
        await input.fill(needle);
        const matches = p.locator(".index-row button");
        assert.equal(await matches.count(), 1, page);
        await matches.click();
      };
      await open();
      await key("Escape");
      await p.locator("canvas:focus").waitFor();
      const canceled = await view();
      assert.deepEqual(canceled.view, prev.view);
      assert.equal(canceled.revision, prev.revision);
      assert.equal(canceled.turn, prev.turn);
      await open();
      await shot(name + "-" + page);
      await btn("Confirm selection").click();
      await p
        .locator(
          "main[aria-busy=false][data-turn='" + (Number(prev.turn) + 1) + "']",
        )
        .waitFor();
    }
    await key("Shift+S");
    await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
    const buf = readFileSync(saved),
      expected = readFileSync(join(src, (output ?? name + "-after") + ".json"));
    assert.ok(buf.equals(expected), name + " save mismatch");
    const before = await view();
    await load(true);
    const back = await view();
    assert.deepEqual(back.view.log, before.view.log);
    assert.deepEqual(back.view.hud, before.view.hud);
    assert.deepEqual(errors, []);
    console.log(
      name,
      back.turn,
      createHash("sha256").update(buf).digest("hex"),
      saved,
    );
  } finally {
    await close();
  }
}
