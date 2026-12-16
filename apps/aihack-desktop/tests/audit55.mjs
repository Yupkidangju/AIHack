import { assertNewSave } from "./save-contract.mjs";
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { start } from "./host.mjs";

const quick =
  "44394052fd1706ad7186d17c9e406530faa935ec97492e542c36c9e899649735";
const alternate =
  "6cf123a8ad9aaed722def0dd622569a3b3dd98f42a0efb4961ed65183e73a267";
const hash = (path) =>
  createHash("sha256").update(readFileSync(path)).digest("hex");
const button = (p, name) => p.getByRole("button", { name, exact: true });
const dialog = (p) => p.getByRole("dialog");
const view = (p) =>
  p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
const ready = (p, turn) =>
  p.locator('main[aria-busy=false][data-turn="' + turn + '"]').waitFor();
const warning = async (p) => {
  await p.locator("dialog, canvas").first().waitFor();
  assert.equal(await p.locator("canvas").count(), 0, "started without warning");
  assert.match(await dialog(p).innerText(), /cannot save/i);
  assert.match(await dialog(p).innerText(), /lost/i);
  assert.ok(
    await button(p, "Cancel").evaluate((el) => el === document.activeElement),
  );
};
function scenario(name, protectedSlots, check) {
  test(name, { timeout: 160000 }, async () => {
    const ctx = await start(
      name,
      protectedSlots !== "alternate" ? "local-turn1" : undefined,
      protectedSlots !== "quick" ? "foreign-turn2" : undefined,
    );
    const { page: p, shot, run } = ctx;
    try {
      p.setDefaultTimeout(18000);
      await button(p, "New game").waitFor();
      const intact = () => {
        if (protectedSlots !== "alternate")
          assert.equal(hash(ctx.saved), quick);
        if (protectedSlots !== "quick")
          assert.equal(hash(join(run, "alternate-save.json")), alternate);
      };
      intact();
      await check({ ...ctx, intact });
      intact();
      assert.deepEqual(ctx.errors, []);
    } catch (e) {
      await shot(name + "-failure").catch(() => {});
      throw e;
    } finally {
      await ctx.close();
    }
  });
}

scenario("full-keyboard", "both", async ({ page: p, intact, shot }) => {
  const title = await view(p);
  assert.ok(title.slots.every((s) => s.writeProtected));
  await p.keyboard.press("Enter");
  await p.getByLabel("Class").waitFor();
  await p.keyboard.press("1");
  await warning(p);
  await shot("no-slot");
  await p.keyboard.press("Escape");
  await dialog(p).waitFor({ state: "hidden" });
  await p.getByLabel("Class").waitFor();
  assert.deepEqual(await view(p), title);
  intact();
  await p.keyboard.press("Enter");
  await warning(p);
  await p.keyboard.press("Enter");
  await dialog(p).waitFor({ state: "hidden" });
  assert.deepEqual(await view(p), title);
  await p.keyboard.press("0");
  await warning(p);
  await button(p, "Load existing game").click();
  await dialog(p)
    .getByRole("button", { name: /Alternate/ })
    .click();
  await ready(p, 2);
  const loaded = await view(p);
  assert.notEqual(loaded.sessionId, title.sessionId);
  assert.deepEqual(
    loaded.slots.map((s) => s.writeProtected),
    [true, false],
  );
  // Both files still exist, but the explicitly loaded slot can now be used.
  await button(p, "Return to title").click();
  await dialog(p).getByRole("button", { name: "Return to title" }).click();
  await button(p, "New game").click();
  await p.getByRole("button", { name: /Begin adventure/ }).click();
  await p.locator("canvas").waitFor();
  await ready(p, 0);
  await button(p, "Save game").click();
  assert.deepEqual(
    await p.locator(".slot").evaluateAll((rows) => rows.map((b) => b.disabled)),
    [true, false],
  );
});

scenario("full-click", "both", async ({ page: p, intact, shot }) => {
  const title = await view(p);
  await button(p, "New game").click();
  await p.getByLabel("Class").selectOption({ label: "Scout" });
  await p.getByLabel("Hero name").fill("하늘");
  await p.getByLabel("World seed").fill("1234");
  const begin = p.getByRole("button", { name: /Begin adventure/ });
  await begin.click();
  await warning(p);
  await button(p, "Cancel").click();
  assert.equal(await p.getByLabel("Hero name").inputValue(), "하늘");
  assert.equal(await p.getByLabel("World seed").inputValue(), "1234");
  assert.equal(await p.getByLabel("Class").inputValue(), "1");
  assert.deepEqual(await view(p), title);
  await begin.click();
  await warning(p);
  await button(p, "Play without saving").click();
  await p.locator("canvas").waitFor();
  await ready(p, 0);
  assert.equal((await view(p)).heroName, "하늘");
  assert.equal((await view(p)).view.hud.campaign.role, "Scout");
  for (let i = 1; i <= 3; i++) {
    await p.keyboard.press(".");
    await ready(p, i);
  }
  const live = await view(p);
  await p.keyboard.press("Shift+S");
  await dialog(p).waitFor();
  assert.deepEqual(
    await p.locator(".slot").evaluateAll((rows) => rows.map((b) => b.disabled)),
    [true, true],
  );
  assert.match(await dialog(p).innerText(), /cannot save/i);
  assert.doesNotMatch(await dialog(p).innerText(), /use another slot/i);
  await shot("no-slot-save");
  await p.keyboard.press("Escape");
  await p.reload();
  await ready(p, 3);
  await button(p, "Save game").click();
  await button(p, "Refresh slots").click();
  await p.getByText(/Session refreshed/).waitFor();
  assert.deepEqual(await view(p), live);
  await button(p, "Load game").click();
  await dialog(p)
    .getByRole("button", { name: /Quick save/ })
    .click();
  await button(p, "Cancel").click();
  assert.deepEqual(await view(p), live);
  intact();
});
scenario("one-empty", "alternate", async ({ page: p, saved }) => {
  await p.keyboard.press("Enter");
  await p.getByLabel("Class").waitFor();
  await p.keyboard.press("F3");
  await p.keyboard.press("1");
  await p.locator("canvas").waitFor();
  await ready(p, 0);
  await p.keyboard.press(".");
  await ready(p, 1);
  await p.keyboard.press("Shift+S");
  await p.getByText("Saved to quick slot.").waitFor();
  assertNewSave(readFileSync(saved), "manual");
  assert.deepEqual(
    (await view(p)).slots.map((s) => s.writeProtected),
    [false, true],
  );
});
scenario("late-change", "alternate", async ({ page: p, saved, run }) => {
  await button(p, "New game").click();
  await p.getByLabel("Class").waitFor();
  const bytes = readFileSync(join(run, "alternate-save.json"));
  writeFileSync(saved, bytes);
  await p.getByRole("button", { name: /Play legacy dungeon/ }).click();
  await warning(p);
  await button(p, "Cancel").click();
  assert.equal(hash(saved), alternate);
});

scenario("empty-alternate", "quick", async ({ page: p, run }) => {
  await button(p, "New game").click();
  await p.getByLabel("Class").waitFor();
  await p.keyboard.press("F3");
  await p.getByRole("button", { name: /Begin adventure/ }).click();
  await p.locator("canvas").waitFor();
  await p.keyboard.press(".");
  await ready(p, 1);
  await p.keyboard.press("Shift+S");
  await dialog(p)
    .getByRole("button", { name: /Alternate/ })
    .click();
  await p.getByText("Saved to alternate slot.").waitFor();
  assertNewSave(readFileSync(join(run, "alternate-save.json")), "manual");
  assert.deepEqual(
    (await view(p)).slots.map((s) => s.writeProtected),
    [true, false],
  );
});
