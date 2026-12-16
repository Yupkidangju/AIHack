import { start } from "./host.mjs";
import test from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync, writeFileSync } from "node:fs";

test("gp6-name-equipment-roundtrip", { timeout: 90000 }, async () => {
  const { page: p, shot, close, saved, errors } = await start("gp6-hero");
  const view = () =>
    p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
  const key = (k) => p.keyboard.press(k);
  try {
    await p.getByRole("button", { name: /^New game/ }).click();
    await p.setViewportSize({ width: 640, height: 480 });
    await p.getByLabel("Class").selectOption({ label: "Scout" });
    await p.getByLabel("Race").selectOption({ label: "Elf" });
    await p.getByText(/100.115.*15 free/).waitFor();
    await p.getByLabel("Class").selectOption({ label: "Knight" });
    const name = p.getByLabel("Hero name");
    await p.getByText(/120.140.*20 free/).waitFor();
    await name.fill("bad/");
    await key("Enter");
    assert.equal(await p.locator("canvas").count(), 0);
    await p.getByRole("button", { name: /Begin adventure/ }).click();
    await p.getByText(/Use up to 12/).waitFor();
    await name.fill("  별빛  42 ");
    await key("Enter");
    await name.focus();
    await key("1");
    await key("Escape");
    assert.equal(await name.inputValue(), "  별빛  42 ");
    assert.equal(await p.getByText(/Use up to 12/).count(), 0);
    await shot("gp6-create");
    await p.getByRole("button", { name: /Begin adventure/ }).click();
    await p.locator("canvas:focus").waitFor();
    const r = await view();
    assert.equal(r.turn, "0");
    assert.equal(r.heroName, "별빛 42");
    assert.equal(r.view.hud.player.ac, 8);
    assert.equal(r.view.hud.campaign.carriedWeight, 120);
    await p.locator(".hero-identity").filter({ hasText: "별빛" }).waitFor();
    await shot("gp6-play");
    await key("Shift+S");
    await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
    const raw = JSON.parse(readFileSync(saved));
    assert.equal(raw.hero_name, r.heroName);
    assert.equal(raw.rng_state.draws, 0);
    assert.equal(raw.turn, 0);
    await p.getByRole("button", { name: "Load game", exact: true }).click();
    await shot("gp6-saved-slot");
    assert.equal(
      await p.locator(".slot strong").first().innerText(),
      "Quick save · 별빛 42 · Knight",
    );
    await p.getByRole("button", { name: /Quick save.*별빛/ }).click();
    await p.getByRole("button", { name: "Confirm load" }).click();
    await p.getByText("Loaded quick slot.", { exact: true }).waitFor();
    assert.equal((await view()).heroName, r.heroName);
    await key("Shift+M");
    await p.getByRole("dialog").getByText(/별빛/).waitFor();
    await key("Escape");
    await key("ArrowRight");
    await p.locator('main[aria-busy=false][data-turn="1"]').waitFor();
    console.log(
      "GP6",
      saved,
      raw.turn,
      raw.rng_state.draws,
      r.view.hud.player.ac,
    );
    assert.deepEqual(errors, []);
  } finally {
    await close();
  }
});

test("gp6-a71-selector", { timeout: 90000 }, async () => {
  const { page: p, close, saved } = await start("gp6-selector");
  const view = () =>
    p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
  try {
    await p.getByRole("button", { name: /^New game/ }).click();
    const before = await view();
    await p.getByLabel("Hero name").fill("A\u180bB");
    await p.getByRole("button", { name: /Begin adventure/ }).click();
    await p
      .locator("canvas")
      .or(p.getByText(/Use up to 12/))
      .waitFor();
    const after = await view();
    assert.equal(after.sessionId, before.sessionId);
    assert.equal(after.revision, before.revision);
    assert.equal(after.turn, before.turn);
    assert.deepEqual(after.slots, before.slots);
    assert.equal(existsSync(saved), false);
  } finally {
    await close();
  }
});

test("gp6-a71-same-name-different-roles", { timeout: 90000 }, async () => {
  const { page: p, shot, errors, close } = await start("gp6-slots");
  const button = (name) => p.getByRole("button", { name, exact: true });
  const key = (k) => p.keyboard.press(k);
  const begin = async (role) => {
    await button("New game").click();
    await p.getByLabel("Class").selectOption({ label: role });
    await p.getByLabel("Hero name").fill("별빛");
    await button(/Begin adventure/).click();
    await p.locator("canvas:focus").waitFor();
  };
  const labels = async () => {
    await button("Load game").click();
    await p.locator(".slot strong").first().waitFor();
    assert.deepEqual(await p.locator(".slot strong").allInnerTexts(), [
      "Quick save · 별빛 · Knight",
      "Alternate · 별빛 · Scout",
    ]);
  };
  try {
    await p.setViewportSize({ width: 640, height: 480 });
    await begin("Knight");
    await key("Shift+S");
    await p.getByText("Saved to quick slot.").waitFor();
    await button("Return to title").click();
    await p
      .getByRole("dialog")
      .getByRole("button", { name: "Return to title" })
      .click();
    await begin("Scout");
    await button("Save game").click();
    await button(/Alternate/).click();
    await p.getByText("Saved to alternate slot.").waitFor();
    await labels();
    await key("Escape");
    await p.reload();
    await p.locator("canvas:focus").waitFor();
    await labels();
    await shot("a71-same-name");
    await button(/Quick save/).click();
    await button("Confirm load").click();
    await p.getByText("Loaded quick slot.").waitFor();
    await labels();
    assert.deepEqual(errors, []);
  } finally {
    await close();
  }
});

test("gp6-a71-protected-slot-metadata", { timeout: 90000 }, async () => {
  const { page: p, shot, close, saved, run } = await start("gp6-protected");
  const alt = run + "/alternate-save.json";
  const sample = (name) =>
    readFileSync(new URL("../../../tests/fixtures/" + name, import.meta.url));
  const view = () =>
    p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
  const labels = async () => {
    await p.reload();
    await p.getByRole("button", { name: /^Load game/ }).click();
    await p.locator(".slot strong").first().waitFor();
    const state = await view();
    assert.deepEqual(
      state.slots.map((s) => s.writeProtected),
      [true, true],
    );
    return p.locator(".slot strong").allInnerTexts();
  };
  try {
    const old = sample("v04_p9_p12_v3.json");
    const legacy = sample("a42_registry_old_v1.json");
    writeFileSync(saved, old);
    writeFileSync(alt, legacy);
    assert.deepEqual(await labels(), ["Quick save · Knight", "Alternate"]);
    await shot("a71-legacy");
    assert.deepEqual(readFileSync(alt), legacy);
    const invalid = JSON.parse(old);
    invalid.hero_name = "A\u180bB";
    const bad = JSON.stringify(invalid);
    writeFileSync(alt, bad);
    assert.deepEqual(await labels(), ["Quick save · Knight", "Alternate"]);
    const before = await view();
    assert.equal(before.slots[1].heroName, undefined);
    assert.equal(before.slots[1].role, undefined);
    await p.getByRole("button", { name: /Alternate/ }).click();
    await p.getByText(/damaged or unsupported/i).waitFor();
    const after = await view();
    assert.equal(after.sessionId, before.sessionId);
    assert.equal(after.revision, before.revision);
    assert.deepEqual(readFileSync(saved), old);
    assert.equal(readFileSync(alt, "utf8"), bad);
  } finally {
    await close();
  }
});
