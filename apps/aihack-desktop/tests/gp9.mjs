import { assertNewSave } from "./save-contract.mjs";
import { interruptAt } from "./motion-stop.mjs";
import { start } from "./host.mjs";
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";

for (const mode of [
  "count",
  "pickup",
  "keys",
  "button",
  "user-focus",
  "digits",
  "delay",
]) {
  test("gp9-" + mode, { timeout: 100000 }, async () => {
    const {
      page: p,
      shot,
      close,
      errors,
      saved,
    } = await start("gp9-" + mode, mode === "digits" ? "gp8-mix" : undefined);
    const key = (k) => p.keyboard.press(k);
    const btn = (name) => p.getByRole("button", { name, exact: true });
    const view = () =>
      p.evaluate(() =>
        window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }),
      );
    const turn = async (n) => {
      await p.waitForFunction(
        (n) =>
          document.querySelector("main[aria-busy=false]")?.dataset.turn ===
          String(n),
        n,
        { timeout: 7000, polling: 16 },
      );
      const v = await view();
      console.log(mode, n, v.revision, v.nextRequestId, v.progress);
      return v;
    };
    const count = async (n, k) => {
      await key("Shift+Digit7");
      for (const c of String(n)) await key(c);
      await key("Enter");
      await key(k);
    };
    try {
      await p.setViewportSize({ width: 640, height: 480 });
      if (mode === "digits") {
        await btn("Load game").click();
        await btn(/Quick save/).click();
        await p.locator("canvas:focus").waitFor();
        const initial = await view();
        const type = async (text) => {
          await key("Shift+Digit7");
          for (const c of text) await key(c);
        };
        for (const [digits, end] of [
          ["1006", "Enter"],
          ["9999", "Escape"],
          ["", "Enter"],
          ["0", "Enter"],
          ["01", "Enter"],
          ["9".repeat(33), "Enter"],
        ]) {
          await type(digits);
          if (digits === "1006") await shot("input-overflow");
          assert.deepEqual(await view(), initial);
          await key(end);
          assert.deepEqual(await view(), initial);
        }
        await type("1006");
        await key("Escape");
        await key("6");
        await turn(1);
        assert.equal(await p.locator(".mapfoot code").innerText(), "9, 4");
        await type("1006");
        for (let i = 0; i < 3; i++) await key("Backspace");
        await key("Enter");
        await key(".");
        assert.equal((await turn(2)).progress.message, "1/1 · complete");
        await count(99, ".");
        await turn(3);
        await key("Escape");
        await p.waitForTimeout(500);
        assert.ok(!(await turn(3)).progress?.next);
        assert.deepEqual(errors, []);
        return;
      }
      await p.getByRole("button", { name: /^New game/ }).click();
      await p.getByLabel("Class").selectOption({ label: "Knight" });
      await p.getByRole("button", { name: /Begin adventure/ }).click();
      await p.locator("canvas:focus").waitFor();
      await turn(0);
      if (mode === "delay") {
        // Rust에는 세 번째 행동까지 전달하고 웹뷰가 답을 받는 시점만 늦춘다.
        await p.evaluate(() => {
          const request = window.fetch.bind(window);
          window.issued = 0;
          window.lag = 1000;
          window.fetch = async (...args) => {
            const result = await request(...args);
            if (
              String(args[0]).includes("game_submit") &&
              ++window.issued === 3
            )
              await new Promise((resolve) => setTimeout(resolve, window.lag));
            return result;
          };
        });
        for (const [i, signal] of ["Escape", "Shift+S", "timeout"].entries()) {
          const n = 3 * (i + 1);
          await p.evaluate(
            (lag) => {
              window.issued = 0;
              window.lag = lag;
            },
            i === 2 ? 11500 : 1000,
          );
          await count(10, ".");
          await p.waitForFunction(() => window.issued === 3, null, {
            timeout: 6000,
          });
          assert.equal((await view()).turn, String(n));
          if (signal === "timeout") {
            await p.getByText(/reply is delayed/i).waitFor({ timeout: 15000 });
            await btn("Refresh session").click();
            await p.waitForTimeout(2000);
          } else {
            await key(signal);
            if (i === 1) {
              await p
                .getByText("Saved to quick slot.", { exact: true })
                .waitFor();
              assert.equal(JSON.parse(readFileSync(saved)).turn, 6);
            }
            await p.waitForTimeout(1500);
          }
          const v = await turn(n);
          assert.equal(v.turn, String(n));
          assert.equal(v.revision, String(n));
          assert.ok(!v.progress?.next);
        }
      } else if (mode === "count") {
        await count(3, "ArrowRight");
        assert.equal((await turn(3)).progress.next, null);
        await shot("east");
        await count(10, ".");
        await turn(6);
        await key("Escape");
        await p.waitForTimeout(500);
        assert.ok(!(await turn(6)).progress?.next);
        await key(".");
        await turn(7);
        await key("Shift+Digit6");
        await turn(8);
        await interruptAt(p, 9, 0, () => count(9, "."));
        assert.ok(!(await turn(9)).progress?.next);

        await key("Shift+S");
        await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
        assert.equal(JSON.parse(readFileSync(saved)).turn, 9);
      } else {
        await key("Shift+Digit3");
        const input = p.getByLabel("Find command or target");
        await input.fill("drop");
        await input.press("Enter");
        await p
          .locator(".index-row button")
          .filter({ hasText: "long sword" })
          .first()
          .click();
        await btn("Confirm selection").click();
        await turn(1);
        await key("Shift+Digit2");
        await p.getByText(/Auto pickup ON/).waitFor({ timeout: 3000 });
        await key("ArrowRight");
        await turn(2);
        const stop = mode === "user-focus";
        if (mode === "pickup") await key("ArrowLeft");
        else {
          if (mode === "keys") await key("Shift+Digit3");
          else await btn("Command directory").click();
          await input.fill("Move");
          await input.press("Enter");
          await p
            .locator(".index-row button")
            .filter({ hasText: /^Move West$/ })
            .click();
          await btn("Confirm selection").click();
          if (stop) {
            await turn(3);
            await key("Tab");
          }
        }
        await p.waitForTimeout(800);
        const result = await view();
        console.log(mode, result.turn, result.progress, result.view.underfoot);
        assert.ok(!result.progress?.next);
        await shot("auto-" + mode);
        await key("Shift+S");
        await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
        const savedState = JSON.parse(readFileSync(saved));
        console.log("auto", savedState.auto_pickup, savedState.rng_state);
        assert.equal(savedState.auto_pickup, true);
        const hash = createHash("sha256")
          .update(readFileSync(saved))
          .digest("hex");
        console.log(mode, hash);
        const inBag = savedState.world.inventory.entries.filter(
          (i) => i.item === 211,
        ).length;
        const onFloor = result.view.underfoot.filter((label) =>
          label.includes("long sword"),
        ).length;
        assert.deepEqual(
          [savedState.turn, savedState.rng_state.draws, inBag, onFloor],
          stop ? [3, 3, 0, 1] : [4, 4, 1, 0],
        );
        if (stop) {
          assert.deepEqual(errors, []);
          return;
        }
        assertNewSave(readFileSync(saved), "equipped");
        assert.equal(savedState.world.inventory.entries.length, 5);
        await btn("Load game").click();
        await btn(/Quick save/).click();
        await btn("Confirm load").click();
        await p.locator("canvas:focus").waitFor();
        assert.equal((await turn(4)).progress.enabled, true);
        await p.waitForTimeout(400);
        await turn(4);
      }
      assert.deepEqual(errors, []);
    } catch (err) {
      console.log((await p.locator("body").innerText()).slice(-640));
      await shot(mode + "-error");
      throw err;
    } finally {
      await close();
    }
  });
}
