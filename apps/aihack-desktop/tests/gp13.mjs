import { start } from "./host.mjs";
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

test("gp13-personal-journal", { timeout: 120000 }, async () => {
  const { page: p, shot, saved, errors, close } = await start("gp13-journal");
  const key = (k) => p.keyboard.press(k);
  const btn = (name) => p.getByRole("button", { name, exact: true });
  const view = () =>
    p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
  const ready = () => p.locator("main[aria-busy=false]").waitFor();
  const map = () => p.locator("canvas:focus").waitFor();
  const input = p.getByLabel("Find command or target");
  const dialog = p.getByRole("dialog");
  async function page(name, expected = name) {
    await key("Shift+Digit3");
    await input.fill(name);
    await input.press("Enter");
    await p.getByRole("dialog", { name: expected, exact: true }).waitFor();
  }
  async function edit(name, prefix, text) {
    await page(name);
    await dialog.getByRole("button", { name: prefix }).click();
    if (text !== undefined)
      await p.getByLabel("Entry", { exact: true }).fill(text);
    await btn("Apply").click();
    await ready();
    await map();
  }
  async function restore() {
    await btn("Load game").click();
    await btn(/Quick save/).click();
    await btn("Confirm load").click();
    await map();
  }
  try {
    await p.setViewportSize({ width: 640, height: 480 });
    await btn(/^New game/).click();
    await p.getByRole("button", { name: /Begin adventure/ }).click();
    await map();
    const initial = await view();
    await page("Annotate");
    await btn(/^Here/).click();
    const field = p.getByLabel("Entry", { exact: true });
    await field.fill("취소");
    await field.dispatchEvent("keydown", { key: "Enter", isComposing: true });
    assert.equal(await field.inputValue(), "취소");
    await key("Escape");
    await map();
    assert.equal((await view()).revision, initial.revision);
    await edit("Annotate", /^Here/, "동쪽 위험");
    const candidates = p.locator(".index-row button");
    const prior = await view();
    let names;
    for (const alias of ["name", "Call", "NAME", "cAlL"]) {
      await page(alias, "Call");
      const rows = await candidates.allInnerTexts();
      names ??= rows;
      assert.deepEqual(rows, names);
      assert.ok(rows.some((s) => s.startsWith("Item a ")));
      await key("Escape");
      await map();
    }
    await page("Discoveries");
    await key("Escape");
    await map();
    await page("Unavailable");
    const unsupported = await dialog.innerText();
    assert.ok(
      !unsupported.includes("name · not supported") &&
        unsupported.includes("shell · not supported"),
    );
    await key("Escape");
    await map();
    await page("name", "Call");
    await input.fill("long sword Cursed");
    await p.getByText("No matches.", { exact: true }).waitFor();
    await input.fill("long sword Uncursed");
    await candidates.click();
    await field.fill("취소");
    await key("Escape");
    await map();
    assert.equal((await view()).revision, prior.revision);
    await page("NaMe", "Call");
    await input.fill("long sword uncursed");
    await candidates.click();
    assert.equal(await field.inputValue(), "");
    await field.fill("별빛");
    await btn("Apply").click();
    await ready();
    await map();
    await edit("Call", /^Pet /, "단짝");
    await edit("Options", /^Auto pickup/);
    await edit("Bindings", /^Search /, "[");
    await edit("Bindings", /^Fire /, "]");
    await edit("Bindings", /^Wait /, "[");
    await p.getByText(/Use an unassigned key/).waitFor();
    const after = await view();
    assert.equal(after.progress.shortcuts["["], "s");
    assert.equal(after.turn, "0");
    assert.equal(after.progress.enabled, true);
    assert.deepEqual(after.view.log, initial.view.log);
    assert.doesNotMatch(JSON.stringify(after), /동쪽|별빛|단짝/);
    await key("Shift+S");
    await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
    const data = JSON.parse(readFileSync(saved));
    assert.equal(data.rng_state.draws, 0);
    assert.deepEqual(Object.values(data.journal.pets), ["단짝"]);
    console.log("gp13", saved);
    await restore();
    await page("name", "Call");
    await input.fill("long sword Uncursed");
    assert.match(await candidates.innerText(), /별빛/);
    await shot("gp13-name");
    await key("Escape");
    await map();
    for (const [name, needle] of [
      ["Annotate", "동쪽 위험"],
      ["Call", "단짝"],
      ["Inventory", "named 별빛"],
      ["Version", "AIHack "],
      ["Versionshort", "AIHack "],
      ["History", "0.3.0"],
      ["Bindings", "extra ["],
      ["Conduct", "Intact"],
      ["Overview", "동쪽 위험"],
      ["Nearby", "단짝"],
    ]) {
      await page(name);
      assert.ok((await dialog.innerText()).includes(needle), name);
      await shot("gp13-" + name);
      await key("Escape");
      await map();
    }
    await key("Control+[");
    await p
      .locator("canvas")
      .dispatchEvent("keydown", { key: "[", isComposing: true });
    await p
      .locator("canvas")
      .dispatchEvent("keydown", { key: "[", repeat: true });
    assert.equal((await view()).turn, "0");
    await key("]");
    await p.getByRole("dialog", { name: "Fire", exact: true }).waitFor();
    await key("Escape");
    await map();
    await key("[");
    await p.locator("main[aria-busy=false][data-turn='1']").waitFor();
    await edit("Bindings", /^Search /, "");
    assert.equal((await view()).progress.shortcuts["["], undefined);
    await edit("Options", /^Reset options/);
    assert.equal((await view()).progress?.shortcuts, undefined);
    assert.equal((await view()).progress?.enabled ?? false, false);
    assert.deepEqual(errors, []);
  } finally {
    await close();
  }
});
