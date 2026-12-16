// 감사 89 사본과 GP14_CAPTURE의 복수 안장·시야 기대 저장을 사용한다.
import { start } from "./host.mjs";
import { mkdtempSync, copyFileSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import assert from "node:assert/strict";
const root = resolve(process.argv[2]);
for (const [name, source, status] of [
  ["missing", "missing"],
  ["sit", "overlap"],
  ["wait", "overlap"],
  ["known", "corrected/pair-Uncursed", "Uncursed"],
  ["cursed", "corrected/pair-Cursed", "Cursed"],
  ["unknown", "corrected/pair-BUC", "BUC?"],
]) {
  const dir = mkdtempSync(join(root, "web-" + name + "-"));
  const src = join(root, source + ".json");
  copyFileSync(src, join(dir, "quick-save.json"));
  const {
    page: p,
    shot,
    errors,
    close,
    saved,
  } = await start(name, undefined, undefined, dir);
  const key = (k) => p.keyboard.press(k),
    btn = (name) => p.getByRole("button", { name, exact: true });
  const view = () =>
    p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
  const q = p.getByLabel("Find command or target"),
    rows = p.locator(".index-row button");
  const map = () => p.locator("canvas:focus").waitFor();
  async function load(again = false) {
    await btn("Load game").click();
    await btn(/Quick save/).click();
    if (again) await btn("Confirm load").click();
    if (name !== "missing") await map();
  }
  async function page(topic) {
    await key("Shift+Digit3");
    await q.fill(topic);
    await q.press("Enter");
    await p.getByRole("dialog", { name: topic, exact: true }).waitFor();
  }
  async function vision() {
    const v = await view(),
      count = v.view.map.tiles.filter((t) => t.visible).length;
    const feed = await p.locator(".feed").innerText();
    console.log(name, count, feed, v.view.hud.conditions);
    assert.equal(count, name === "sit" ? 1 : 14);
    assert.equal(feed.includes("You can see again."), name === "wait");
    assert.equal(v.view.log.includes("You can see again."), name === "wait");
    if (name === "sit") assert.match(feed, /Mud covers/);
  }
  try {
    await p.setViewportSize({ width: 640, height: 480 });
    await load();
    if (name === "missing") {
      await p
        .getByText(/damaged or unsupported/)
        .first()
        .waitFor();
      assert.equal(await p.locator("canvas").count(), 0);
      assert.ok(readFileSync(saved).equals(readFileSync(src)));
      await shot("refused");
      console.log("missing rejected and original preserved");
      continue;
    }
    const before = await view();
    if (status) {
      await page("Ride");
      assert.equal(await rows.count(), 2);
      await q.fill("saddle Blessed");
      assert.match(await rows.innerText(), /f saddle Blessed/);
      await rows.click();
      await key("Escape");
      await map();
      const canceled = await view();
      assert.deepEqual(canceled.view, before.view);
      assert.equal(canceled.revision, before.revision);
      await page("Ride");
      for (const other of ["Cursed", "Uncursed", "BUC?"].filter(
        (x) => x !== status,
      )) {
        await q.fill("saddle " + other);
        await p.getByText("No matches.", { exact: true }).waitFor();
        assert.equal(await rows.count(), 0);
      }
      await q.fill("saddle " + status);
      assert.equal(
        await rows.innerText(),
        "Mount pony (7,3) · h saddle " + status,
      );
      await rows.click();
      await shot(name);
      await btn("Confirm selection").click();
    } else if (name === "sit") {
      await page("Sit");
      await rows.click();
      await btn("Confirm selection").click();
    } else await key("Period");
    await p
      .locator(
        "main[aria-busy=false][data-turn='" + (Number(before.turn) + 1) + "']",
      )
      .waitFor();
    if (!status) {
      await vision();
      await shot(name + "-feed");
    }
    await key("Shift+S");
    await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
    const raw = readFileSync(saved);
    if (name !== "wait")
      assert.ok(
        raw.equals(
          readFileSync(
            join(
              root,
              "corrected",
              status
                ? "chosen-" + status.replace("?", "") + ".json"
                : "after.json",
            ),
          ),
        ),
      );
    await load(true);
    if (!status) {
      await vision();
      await key("Shift+M");
      const log = await p.locator(".history").innerText();
      await shot(name + "-history");
      assert.equal(log.includes("You can see again."), name === "wait");
      if (name === "sit") assert.match(log, /Mud covers/);
    } else {
      await page("Ride");
      assert.match(await rows.innerText(), /Dismount/);
      console.log(status, JSON.parse(raw).world.abilities.mount);
    }
    assert.deepEqual(errors, []);
  } finally {
    await close();
  }
}
