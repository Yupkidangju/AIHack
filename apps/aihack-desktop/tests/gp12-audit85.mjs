// GP12_H_CAPTURE의 동작 전후 저장으로 실제 WebView2와 공통 엔진을 비교한다.
import { start } from "./host.mjs";
import assert from "node:assert/strict";
import { join, resolve } from "node:path";
import { readFileSync, copyFileSync, mkdtempSync } from "node:fs";
const src = resolve(process.argv[2]),
  out = resolve(process.argv[3]);
for (const page of ["Kick", "Force", "Untrap"]) {
  for (const known of [true, false]) {
    const kick = page === "Kick",
      base = kick ? "floor" : page + "-" + known;
    for (const label of kick
      ? [known ? "rock x3" : "food ration x2"]
      : ["Pack", "Floor"]) {
      const dir = mkdtempSync(join(out, base + "-"));
      const file = (n) => join(src, n + ".json");
      copyFileSync(file(base), join(dir, "quick-save.json"));
      const {
        page: p,
        shot,
        saved,
        errors,
        close,
      } = await start(
        "a85-" + page + "-" + known + "-" + (kick ? "kick" : label),
        undefined,
        undefined,
        dir,
      );
      const key = (k) => p.keyboard.press(k),
        btn = (name) => p.getByRole("button", { name, exact: true });
      const input = p.getByLabel("Find command or target");
      const rows = p.locator(".index-row button");
      const map = () => p.locator("canvas:focus").waitFor();
      async function load(again) {
        await btn("Load game").click();
        await btn(/Quick save/).click();
        if (again) await btn("Confirm load").click();
        await map();
      }
      async function open() {
        await key("Shift+Digit3");
        await input.fill(page);
        await input.press("Enter");
        await p.getByRole("dialog", { name: page, exact: true }).waitFor();
      }
      const view = () =>
        p.evaluate(() =>
          window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }),
        );
      try {
        await p.setViewportSize({ width: 640, height: 480 });
        await load(false);

        const name = kick ? (known ? "rock" : "food") : base + "-" + label;
        const before = await view();
        await open();
        if (!kick) {
          for (const status of [
            "Uncursed",
            "Cursed",
            known ? "BUC?" : "Blessed",
          ]) {
            await input.fill("chest " + status);
            await p.getByText("No matches.", { exact: true }).waitFor();
            assert.equal(await rows.count(), 0);
          }
          await input.fill("chest " + (known ? "Blessed" : "BUC?"));
          assert.equal(await rows.count(), 2);
        }
        const query = kick
          ? label
          : label + " chest " + (known ? "Blessed" : "BUC?");
        await input.fill(query);
        assert.equal(await rows.count(), 1);
        console.log(name, await rows.innerText());
        await rows.click();
        await key("Escape");
        await map();
        const canceled = await view();
        assert.equal(canceled.turn, before.turn);
        assert.ok(Array.isArray(before.view.log));
        assert.ok(Array.isArray(canceled.view.log));
        assert.deepEqual(canceled.view.log, before.view.log);
        assert.equal(canceled.revision, before.revision);
        await open();
        await input.fill(query);
        await rows.click();
        await shot(name + "-selection");
        await btn("Confirm selection").click();
        await p
          .locator(
            "main[data-turn='" +
              (Number(before.turn) + 1) +
              "'][aria-busy=false]",
          )
          .waitFor();
        await key("Shift+S");
        await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
        assert.deepEqual(
          JSON.parse(readFileSync(saved)),
          JSON.parse(readFileSync(file(name))),
          name + " full save",
        );
        copyFileSync(saved, join(dir, name + ".json"));
        await load(true);
        if (kick) {
          await key("Shift+M");
          const history = await p.locator(".history").innerText();
          console.log(history);
          assert.ok(history.includes("floor " + label));
          assert.doesNotMatch(history, /EntityId|10, ?4/);
          await shot(name + "-history");
        }
        assert.deepEqual(errors, []);
      } finally {
        await close();
      }
    }
  }
}
