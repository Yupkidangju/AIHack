import test from "node:test";
import assert from "node:assert/strict";
import { start } from "./host.mjs";
import { readFileSync } from "node:fs";
test(
  "gp7 public directory and partial pickup",
  { timeout: 90000 },
  async () => {
    const {
      page: p,
      close,
      shot,
      saved,
      errors,
    } = await start("gp7-shop", "gp4-shop");
    const btn = (name) => p.getByRole("button", { name, exact: true });
    const key = (k) => p.keyboard.press(k);
    const view = () =>
      p.evaluate(() =>
        window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }),
      );
    try {
      await p.setViewportSize({ width: 640, height: 480 });
      await btn("Load game").click();
      await btn(/Quick save/).click();
      await p.locator("canvas:focus").waitFor();
      const before = await view();
      await key("Shift+Semicolon");
      await p.getByRole("dialog", { name: "Underfoot" }).waitFor();
      await shot("floor");
      await key("Escape");
      await p.locator("canvas:focus").waitFor();
      await key("Shift+Digit3");
      await p.getByRole("dialog", { name: "Command directory" }).waitFor();
      await shot("opened");
      const search = p.getByLabel("Find command or target");
      await search.fill("pickup");
      await shot("index");
      await search.press("Enter");
      const row = p.locator(".index-row button").first();
      await row.click();
      await p.getByRole("spinbutton").fill("1");
      await btn("Reverse").click();
      await shot("selection");
      const selected = await view();
      assert.equal(selected.revision, before.revision);
      await btn("Confirm selection").click();
      await p.locator('main[aria-busy=false][data-turn="1"]').waitFor();
      const after = await view();
      assert.equal(after.view.hud.player.shopDebt, 80);
      await key("Shift+S");
      await p.getByText("Saved to quick slot.").waitFor();
      assert.equal(JSON.parse(readFileSync(saved)).world.shop_debt, 80);
      await btn("Command directory").click();
      await search.fill("settle");
      await search.press("Enter");
      await p.locator(".index-row button").first().click();
      await btn("Confirm selection").click();
      await p.locator('main[aria-busy=false][data-turn="2"]').waitFor();
      assert.equal((await view()).view.hud.player.shopDebt, 0);
      if (process.env.AIHACK_GP7_COMPARE) {
        const expected = process.env.AIHACK_GP7_COMPARE;
        assert.ok(
          readFileSync(saved).equals(readFileSync(expected + "/shop-0.json")),
        );
        await key("Shift+S");
        await p.getByText("Saved to quick slot.").waitFor();
        assert.ok(
          readFileSync(saved).equals(readFileSync(expected + "/shop-1.json")),
        );
      }
      assert.deepEqual(errors, []);
    } finally {
      await close();
    }
  },
);

test(
  "gp7 filter, reverse and multiple pickup",
  { timeout: 90000 },
  async () => {
    const {
      page: p,
      shot,
      close,
      errors,
    } = await start("gp7-multiple", "gp4-pile");
    const button = (name) => p.getByRole("button", { name, exact: true });
    try {
      await button("Load game").click();
      await button(/Quick save/).click();
      await p.locator("canvas:focus").waitFor();
      await button("Command directory").click();
      const find = p.getByLabel("Find command or target");
      await find.fill("pickup");
      await find.press("Enter");
      await button("Select listed").click();
      await p.getByText(/37 selected/).waitFor();
      await button("Invert").click();
      assert.ok(await button("Confirm selection").isDisabled());
      await find.fill("dagger");
      await button("Select listed").click();
      await find.fill("rock");
      await button("Reverse").click();
      await p.locator(".index-row button").first().click();
      await p.getByText(/2 selected.*1 hidden/).waitFor();
      await shot("gp7-batch");
      await button("Confirm selection").click();
      await p.locator('main[aria-busy=false][data-turn="2"]').waitFor();
      const g = await p.evaluate(() =>
        window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }),
      );
      assert.equal(g.view.underfoot.length, 35);
      assert.ok(g.view.underfoot.every((s) => s.startsWith("rock ")));
      assert.deepEqual(errors, []);
    } finally {
      await close();
    }
  },
);

test(
  "gp7 directory filters the moved item rather than the container",
  { timeout: 90000 },
  async () => {
    const {
      page: p,
      close,
      errors,
      saved,
    } = await start("gp7-buc", "gp4-bags");
    const button = (name) => p.getByRole("button", { name, exact: true });
    const search = p.getByLabel("Find command or target");
    const rows = p.locator(".index-row button");
    const view = () =>
      p.evaluate(() =>
        window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }),
      );
    const topic = async (name) => {
      await button("Command directory").click();
      await search.fill(name);
      await search.press("Enter");
      await p.getByRole("dialog", { name, exact: true }).waitFor();
    };
    try {
      const original = readFileSync(saved);
      await button("Load game").click();
      await button(/Quick save/).click();
      await p.locator("canvas:focus").waitFor();
      const before = await view();
      await topic("Drop");
      await search.fill("uncursed");
      assert.equal(await rows.count(), 5);
      await search.fill("cUrSeD");
      assert.equal(await rows.count(), 0);
      assert.ok(await button("Select listed").isDisabled());
      assert.ok(await button("Confirm selection").isDisabled());
      await p.keyboard.press("Escape");
      for (const name of ["Take", "Tip"]) {
        await topic(name);
        await search.fill("Blessed");
        assert.equal(await rows.count(), 0);
        await search.fill("rock BUC?");
        assert.equal(await rows.count(), 3);
        await button("Reverse").click();
        await button("Select listed").click();
        await button("Invert").click();
        assert.ok(await button("Confirm selection").isDisabled());
        await p.keyboard.press("Escape");
      }
      const after = await view();
      assert.equal(before.revision, after.revision);
      assert.deepEqual(before.view, after.view);
      assert.ok(readFileSync(saved).equals(original));
      assert.deepEqual(errors, []);
    } finally {
      await close();
    }
  },
);
