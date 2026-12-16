import { start } from "./host.mjs";
import { interruptAt } from "./motion-stop.mjs";
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

for (const mode of ["travel", "stop", "prefix", "pointer", "runs", "sword"]) {
  test("gp10-" + mode, { timeout: 100000 }, async () => {
    const {
      page: p,
      shot,
      close,
      errors,
      saved,
    } = await start("gp10-" + mode, mode === "sword" ? undefined : "gp8-mix");
    const btn = (name) => p.getByRole("button", { name, exact: true });
    const key = (k) => p.keyboard.press(k);
    async function sequence(...keys) {
      for (const k of keys) await key(k);
    }
    const prefix = (...keys) => sequence("Semicolon", ...keys);
    const view = () =>
      p.evaluate(() =>
        window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }),
      );
    const stable = async (n) => {
      await p.waitForFunction(
        (n) => {
          const el = document.querySelector("main");
          return (
            el.dataset.turn === String(n) &&
            el.getAttribute("aria-busy") === "false"
          );
        },
        n,
        { timeout: 5000 },
      );
      const result = await view();
      console.log(
        mode,
        n,
        result.revision,
        result.nextRequestId,
        result.view.map.player,
        result.progress,
      );
      assert.equal(result.turn, String(n));
      return result;
    };
    const notice = (text) =>
      p.locator(".feed .notice").filter({ hasText: text }).waitFor();
    try {
      await p.setViewportSize({ width: 640, height: 480 });
      const click = async (dx, dy = 0) => {
        const b = await p.locator("canvas").boundingBox();
        await p.mouse.click(
          b.x + b.width / 2 + dx * 29,
          b.y + b.height / 2 + dy * 29,
        );
      };
      if (mode === "sword") {
        await btn(/^New game/).click();
        await p.getByLabel("Class").selectOption({ label: "Knight" });
        await btn(/Begin adventure/).click();
        await p.locator("canvas:focus").waitFor();
        await key("Shift+Digit3");
        const input = p.getByLabel("Find command or target");
        await input.fill("drop");
        await input.press("Enter");
        await p
          .locator(".index-row button")
          .filter({ hasText: "long sword" })
          .click();
        await btn("Confirm selection").click();
        await stable(1);
        await key("Shift+Digit2");
        await notice("Auto pickup ON");
        await key("ArrowRight");
        const east = await stable(2);
        await prefix("n", "ArrowLeft");
        await notice("occupied");
        const blocked = await stable(2);
        await prefix("n");
        await click(-1);
        await notice("occupied");
        await p.waitForTimeout(500);
        const after = await stable(2);
        assert.deepEqual(after.view, east.view);
        assert.deepEqual(after.progress, blocked.progress);
        assert.equal(after.progress.next, null);
        assert.equal(+after.nextRequestId, +blocked.nextRequestId + 1);
        await shot("sword-stop");
        await key("Shift+S");
        await notice("Saved to quick slot.");
        const data = JSON.parse(readFileSync(saved));
        assert.equal(data.turn, 2);
        assert.equal(data.rng_state.draws, 2);
        assert.deepEqual(
          data.world.inventory.entries.map((i) => i.letter),
          ["b", "c", "d", "e"],
        );
        assert.deepEqual(
          data.world.entities.entities[210].payload.Item.location.OnMap.pos,
          { x: 8, y: 4 },
        );
        await prefix("n", "Escape");
        await click(-1);
        const normal = await stable(4);
        assert.equal(normal.view.inventory.length, 5);
        assert.deepEqual(errors, []);
        return;
      }
      await btn("Load game").click();
      await btn(/Quick save/).click();
      await p.locator("canvas:focus").waitFor();
      const before = await stable(0);
      if (mode === "pointer") {
        for (const m of ["n", "f"]) {
          await prefix(m);
          await click(-1, -1);
          await notice("occupied");
          const pet = await stable(0);
          assert.deepEqual(pet.view, before.view);
          assert.equal(pet.progress.next, null);
        }
        const ready = await view();
        for (const [m, x] of [
          ["", 1],
          ["r", 0],
          ["n", 0],
          ["f", 3],
        ]) {
          await prefix(...(m ? [m] : []));
          await click(x);
          await notice("cancelled");
          assert.deepEqual(await view(), ready);
        }
        await prefix("f");
        await click(1);
        const fight = await stable(1);
        assert.deepEqual(fight.view.map.player, before.view.map.player);
        assert.ok(fight.view.log.some((l) => l.includes("empty air")));
        await prefix("n");
        await click(1);
        assert.deepEqual((await stable(2)).view.map.player, { x: 9, y: 4 });
        await click(0);
        assert.deepEqual((await stable(3)).view.map.player, { x: 9, y: 4 });
      } else if (mode === "runs") {
        await prefix("u");
        await click(1);
        await notice("junction");
        await stable(1);
        for (const [m, n] of [
          ["r", 2],
          ["q", 3],
          ["g", 4],
        ]) {
          await interruptAt(p, n, 0, async () => {
            await prefix(m);
            await click(1);
          });
          assert.deepEqual((await stable(n)).view.map.player, {
            x: 8 + n,
            y: 4,
          });
        }
        assert.deepEqual(errors, []);
        return;
      } else if (mode === "travel") {
        await prefix("t", "0", ",", "0", "Enter");
        await notice("No known route");
        await key("Escape");
        assert.equal((await stable(0)).revision, before.revision);
        await prefix("t", "1", "1", ",", "4", "Enter");
        await notice("steps 3");
        await shot("preview");
        await key("Escape");
        await p.waitForTimeout(300);
        assert.deepEqual((await view()).view, before.view);
        await prefix("t");
        const box = await p.locator("canvas").boundingBox();
        await p.mouse.click(box.x + box.width / 2 + 87, box.y + box.height / 2);
        await notice("11,4");
        await stable(0);
        await key("Enter");
        const end = await stable(3);
        assert.equal(end.progress.next, null);
        assert.deepEqual(end.view.map.player, { x: 11, y: 4 });
        await shot("arrival");
      } else if (mode === "stop") {
        await interruptAt(p, 1, 0, () => prefix("r", "ArrowRight"));
        await interruptAt(p, 3, 1, () => prefix("q", "6"));
        const result = await stable(3);
        assert.deepEqual(result.view.map.player, { x: 11, y: 4 });
      } else {
        await prefix("n", "7");
        await notice("occupied");
        await prefix("f", "7");
        await notice("occupied");
        assert.deepEqual((await stable(0)).view, before.view);
        await prefix("u", "6");
        await notice("junction");
        const rush = await stable(1);
        assert.deepEqual(rush.view.map.player, { x: 9, y: 4 });
        await prefix("f", "ArrowRight");
        const fight = await stable(2);
        assert.deepEqual(fight.view.map.player, rush.view.map.player);
        await prefix("n", "ArrowRight");
        await stable(3);
        await shot("prefix");
      }
      await key("Shift+S");
      await notice("Saved to quick slot.");
      const data = readFileSync(saved);
      assert.equal(JSON.parse(data).turn, 3);
      await btn("Load game").click();
      await btn(/Quick save/).click();
      await btn("Confirm load").click();
      await p.locator("canvas:focus").waitFor();
      await p.waitForTimeout(480);
      assert.ok(!(await stable(3)).progress?.next);
      await key("Shift+S");
      await notice("Saved to quick slot.");
      assert.ok(data.equals(readFileSync(saved)));
      assert.deepEqual(errors, []);
    } catch (err) {
      console.log((await p.locator("body").innerText()).slice(-510));
      await shot(mode + "-error");
      throw err;
    } finally {
      await close();
    }
  });
}
