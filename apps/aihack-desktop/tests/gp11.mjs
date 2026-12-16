import { start } from "./host.mjs";
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";

for (const mode of ["equipment", "shop", "remove"]) {
  test("gp11-" + mode, { timeout: 160000 }, async () => {
    const {
      page: p,
      close,
      errors,
      saved,
      shot,
    } = await start(
      "gp11-" + mode,
      mode === "remove" ? undefined : "gp11-" + mode,
    );
    const btn = (name) => p.getByRole("button", { name, exact: true });
    const key = (k) => p.keyboard.press(k);
    const view = () =>
      p.evaluate(() =>
        window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }),
      );
    async function open(page) {
      await key("Shift+Digit3");
      const q = p.getByLabel("Find command or target");
      await q.fill(page);
      await q.press("Enter");
      await p.getByRole("dialog", { name: page, exact: true }).waitFor();
    }
    async function use(page, label, n) {
      await open(page);
      const row = p.locator(".index-row button").filter({ hasText: label });
      await row.click();
      await btn("Confirm selection").click();
      await p.locator("dialog").waitFor({ state: "hidden" });
      await p.locator("main[aria-busy=false]").waitFor();
      const v = await view();
      console.log(page, n, v.turn, v.revision, v.progress);
      assert.equal(v.turn, String(n));
    }
    async function save() {
      await key("Shift+S");
      await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
      const data = readFileSync(saved);
      const s = JSON.parse(data);
      console.log(
        mode,
        s.turn,
        s.rng_state,
        s.world.inventory,
        createHash("sha256").update(data).digest("hex"),
      );
      return s;
    }
    async function load(again = false) {
      await btn("Load game").click();
      await btn(/Quick save/).click();
      if (again) await btn("Confirm load").click();
      await p.locator("canvas:focus").waitFor();
    }
    try {
      await p.setViewportSize({ width: 640, height: 480 });
      if (mode === "remove") {
        await btn(/^New game/).click();
        await p.getByLabel("Class").selectOption({ label: "Knight" });
        await btn(/Begin adventure/).click();
        await p.locator("canvas:focus").waitFor();
        await open("Takeoffall");
        await p.locator(".index-row button").click();
        await p.evaluate(() => {
          const main = document.querySelector("main");
          const observer = new MutationObserver(() => {
            if (
              main.dataset.turn === "1" &&
              main.getAttribute("aria-busy") === "false"
            ) {
              observer.disconnect();
              window.dispatchEvent(
                new KeyboardEvent("keydown", { key: "Escape", code: "Escape" }),
              );
            }
          });
          observer.observe(main, {
            attributes: true,
            attributeFilter: ["data-turn", "aria-busy"],
          });
        });
        await btn("Confirm selection").click();
        await p.waitForFunction(
          () => document.querySelector("main").dataset.turn === "1",
        );
        await p.waitForTimeout(500);
        const stopped = await save();
        assert.equal(stopped.turn, 1);
        assert.ok(stopped.world.inventory.equipped_body);
        assert.ok(!stopped.world.inventory.equipped_shield);
        await load(true);
        await p.waitForTimeout(450);
        assert.equal((await view()).turn, "1");
        await use("Takeoffall", "Remove", 2);
        const end = await save();
        assert.ok(!end.world.inventory.equipped_body);
        assert.equal(end.world.inventory.entries.length, 5);
      } else {
        await load();
        if (mode === "equipment") {
          await use("Secondary", "war hammer", 0);
          await use("Swap", "war hammer", 1);
          await use("Quiver", "rune arrow", 1);
          await use("TakeOff", "shield", 2);
          await use("Twoweapon", "Enable", 2);
          await open("Equipment");
          const rows = await p.locator(".index-info").allInnerTexts();
          assert.ok(
            rows.some(
              (l) => l.includes("Off hand") && l.includes("long sword"),
            ),
          );
          assert.ok(rows.some((l) => l.includes("Quiver") && l.includes("x2")));
          await shot("off-hand");
          await key("Escape");
          const first = await save();
          assert.ok(first.world.inventory.dual);
          await load(true);
          await use("Twoweapon", "Disable", 2);
          await use("Wield", "rune bow", 3);
          await use("Fire", "Fire East", 4);
          const s = await save();
          assert.ok(s.world.inventory.quiver);
          await load(true);
          await use("Fire", "Fire East", 5);
          const last = await save();
          assert.ok(!last.world.inventory.quiver);
        } else {
          await use("Buy", "rune bow", 1);
          await use("Buy", "rune arrow", 2);
          await use("Buy", "rune arrow", 3);
          await use("Quiver", "rune arrow", 3);
          await open("Fire");
          await p
            .getByText("Wield a rune bow first.", { exact: true })
            .waitFor();
          await key("Escape");
          await use("TakeOff", "shield", 4);
          await use("Wield", "rune bow", 5);
          await use("Fire", "Fire East", 6);
          const data = await save();
          assert.ok(data.world.inventory.quiver);
          assert.ok(data.world.gold < 400);
        }
      }
      const before = readFileSync(saved);
      await load(true);
      await save();
      assert.ok(before.equals(readFileSync(saved)));
      assert.deepEqual(errors, []);
    } catch (err) {
      console.log((await p.locator("body").innerText()).slice(-750));
      await shot(mode + "-error");
      throw err;
    } finally {
      await close();
    }
  });
}
