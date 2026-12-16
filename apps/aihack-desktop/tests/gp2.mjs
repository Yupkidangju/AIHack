import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { start } from "./host.mjs";

test("gp2-equipped-history", async () => {
  const { page: p, close, shot, saved, errors } = await start("gp2-equipped");
  const key = (k) => p.keyboard.press(k);
  const turn = (n) =>
    p.locator('main[aria-busy=false][data-turn="' + n + '"]').waitFor();
  const btn = (name) => p.getByRole("button", { name, exact: true });
  try {
    await btn("New game").click();
    await p.getByLabel("Class").selectOption({ label: "Knight" });
    await p.locator(".creation h1").click();
    await p.keyboard.press("F3");
    await btn(/Begin adventure/).click();
    await p.locator("canvas:focus").waitFor();
    await key("e");
    await p.getByRole("dialog").waitFor();
    await key("b");
    await turn(1);
    await p.locator("[data-item=b]").click();
    await p.getByRole("button", { name: /take off body armor/i }).click();
    await turn(2);
    await key("Shift+S");
    await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
    const file = JSON.parse(readFileSync(saved, "utf8"));
    console.log(file.turn, file.rng_state, file.item_notes);
    await btn("Load game").click();
    await btn(/Quick save/).click();
    await btn("Confirm load").click();
    await p.getByText("Loaded quick slot.", { exact: true }).waitFor();
    await key("Shift+M");
    await p.locator(".history").waitFor();
    const lines = await p.locator(".history").innerText();
    console.log(lines);
    await shot("gp2-armor");
    assert.match(lines, /take off your body armor\. · b leather armor x1/i);
    assert.match(lines, /equip Body · b leather armor x1/);
    assert.equal(file.turn, 2);
    assert.deepEqual(errors, []);
  } finally {
    await close();
  }
});
