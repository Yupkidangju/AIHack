import { start } from "./host.mjs";
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync as read } from "node:fs";
import { join } from "node:path";

function loot(name, check) {
  test("gp4-" + name, { timeout: 100000 }, async () => {
    const {
      page: p,
      shot,
      close,
      saved,
      errors,
    } = await start("gp4-" + name, "gp4-" + name);
    const key = (k) => p.keyboard.press(k);
    const view = () =>
      p.evaluate(() =>
        window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }),
      );
    const btn = (name) => p.getByRole("button", { name, exact: true });
    const turn = (n) =>
      p.locator('main[aria-busy=false][data-turn="' + n + '"]').waitFor();
    try {
      const original = read(saved);
      await btn("Load game").click();
      await btn(/Quick save/).click();
      await p.locator("canvas:focus").waitFor();
      const before = await view();
      await check({ p, key, view, before, shot, turn });
      await turn(1);
      assert.deepEqual(read(saved), original);
      const after = await view();
      assert.equal(+after.nextRequestId, +before.nextRequestId + 1);
      await p.locator("canvas").focus();
      await key("Shift+S");
      await p.getByText("Saved to quick slot.").waitFor();
      if (process.env.AIHACK_GP4_COMPARE)
        assert.ok(
          read(saved).equals(
            read(join(process.env.AIHACK_GP4_COMPARE, name + "-after.json")),
          ),
          "Classic/engine save mismatch",
        );
      await btn("Load game").click();
      await btn(/Quick save/).click();
      await btn("Confirm load").click();
      await p.getByText("Loaded quick slot.").waitFor();
      const restored = await view();
      for (const field of ["inventory", "underfoot", "log", "hud", "map"])
        assert.deepEqual(restored.view[field], after.view[field]);
      await key(".");
      await turn(2);
      assert.deepEqual(errors, []);
    } finally {
      await close();
    }
  });
}
loot("bags", async ({ p, key, view, before, shot, turn }) => {
  const rows = p.locator(".inventory .row").filter({ hasText: /Take rock/i });
  const takes = before.view.actions
    .filter((a) => a.kind === "ContainerTake")
    .map((a) => a.label);
  console.log(takes, await rows.allInnerTexts());
  await shot("bags");
  assert.equal(new Set(takes).size, 3);
  assert.match(takes[2], /rock x2.*Blessed/i);
  await key("?");
  const query = p.getByLabel("Filter commands");
  await query.fill("rock x2");
  await p
    .locator("dialog .line")
    .filter({ hasText: /rock x2.*Blessed/i })
    .waitFor();
  await key("Escape");
  assert.deepEqual(await view(), before);
  await p.getByLabel("Sort items").selectOption("reverse");
  await p.getByLabel("Filter", { exact: true }).fill("Blessed");
  assert.equal(await rows.count(), 2);
  await rows.filter({ hasText: /×2/ }).click();
  await turn(1);
  const v = (await view()).view;
  assert.equal(v.inventory.at(-1).quantity, 2);
  assert.equal(v.contents.length, 2);
  assert.ok(v.contents.every((i) => i.quantity === 1));
  assert.equal(v.hud.campaign.carriedWeight, 140);
});
loot("pile", async ({ p, key, view, before, shot, turn }) => {
  assert.equal(before.view.underfoot.length, 37);
  await p.locator("canvas").hover({ position: { x: 8, y: 8 } });
  await p.getByRole("button", { name: /Underfoot/ }).click();
  const rows = p.locator("dialog .line");
  await rows.nth(36).waitFor();
  assert.equal(await rows.count(), 37);
  await key("Escape");
  assert.deepEqual(await view(), before);
  await key(",");
  await p.getByLabel("Filter commands").fill("dagger");
  assert.equal(await rows.count(), 1);
  await shot("pile");
  await key("Enter");
  await turn(1);
  const v = (await view()).view;
  assert.equal(v.inventory.at(-1).name, "dagger");
  assert.equal(v.underfoot.length, 36);
  assert.ok(v.underfoot.every((x) => x.startsWith("rock ")));
});

test("gp4-shop-recovery", { timeout: 100000 }, async () => {
  const {
    page: p,
    shot,
    close,
    saved,
    errors,
  } = await start("gp4-shop", "gp4-shop");
  const btn = (name) => p.getByRole("button", { name, exact: true });
  const key = (k) => p.keyboard.press(k);
  const view = () =>
    p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
  const turn = (n) =>
    p.locator('main[aria-busy=false][data-turn="' + n + '"]').waitFor();
  const check = async (n, weight, debt, gold) => {
    await turn(n);
    const { view: v } = await view();
    assert.equal(v.hud.campaign.carriedWeight, weight);
    assert.equal(v.hud.player.shopDebt, debt);
    assert.equal(v.hud.player.gold, gold);
    console.log(n, weight, debt, gold, v.map.player, v.log.slice(-2));
    return v;
  };
  const save = async (name) => {
    await p.locator("canvas").focus();
    await key("Shift+S");
    await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
    const bytes = read(saved);
    if (process.env.AIHACK_GP4_COMPARE)
      assert.ok(
        bytes.equals(
          read(join(process.env.AIHACK_GP4_COMPARE, name + ".json")),
        ),
        name,
      );
    return bytes;
  };
  try {
    await btn("Load game").click();
    await btn(/Quick save/).click();
    await p.locator("canvas:focus").waitFor();
    const first = await check(0, 140, 0, 500);
    assert.match(first.underfoot[0], /x2.*unpaid 160g/i);
    await key(",");
    const taken = await check(1, 150, 160, 500);
    assert.equal(taken.inventory.at(-1).facts.bill.unit_price, 80);
    const before = await view();
    await key("ArrowLeft");
    await p.locator(".notice").filter({ hasText: "150/140" }).waitFor();
    assert.deepEqual(await view(), before);
    await shot("gp4-debt");
    await save("shop-after");
    await btn("Load game").click();
    await btn(/Quick save/).click();
    await btn("Confirm load").click();
    await p.getByText("Loaded quick slot.").waitFor();
    assert.deepEqual((await view()).view.log, taken.log);
    await key("d");
    await p.getByRole("dialog").waitFor();
    await key("f");
    const returned = await check(2, 140, 0, 500);
    assert.deepEqual(returned.underfoot, first.underfoot);
    await key(",");
    await check(3, 150, 160, 500);
    await key("?");
    await p.getByLabel("Filter commands").fill("Pay");
    await p.locator("dialog .line").filter({ hasText: /^Pay$/ }).click();
    const paid = await check(4, 150, 0, 340);
    assert.ok(!paid.inventory.at(-1).facts.bill);
    await key("q");
    await p.getByRole("dialog").waitFor();
    await key("e");
    await check(5, 130, 0, 340);
    await key("ArrowLeft");
    const moved = await check(6, 130, 0, 340);
    assert.deepEqual(moved.map.player, { x: 34, y: 3 });
    await save("shop-end");
    await shot("gp4-recovered");
    assert.deepEqual(errors, []);
  } finally {
    await close();
  }
});
