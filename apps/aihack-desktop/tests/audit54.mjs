import { assertNewSave } from "./save-contract.mjs";
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { createHash } from "node:crypto";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
import { start } from "./host.mjs";

const fixture = (name) =>
  gunzipSync(
    readFileSync(new URL("./fixtures/" + name + ".json.gz", import.meta.url)),
  );
const foreign = fixture("foreign-turn2");
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
assert.equal(
  hash(foreign),
  "6cf123a8ad9aaed722def0dd622569a3b3dd98f42a0efb4961ed65183e73a267",
);
const button = (p, name) => p.getByRole("button", { name, exact: true });
const slot = (p, id) =>
  p
    .locator("dialog .slot")
    .filter({ hasText: id === "quick" ? "Quick save" : "Alternate" });
const turn = (p, n) =>
  p.locator('main[data-turn="' + n + '"][aria-busy=false]').waitFor();
const view = (p) =>
  p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
const snapshot = async (p) => {
  const { sessionId, revision, turn, view: v } = await view(p);
  return { sessionId, revision, turn, view: v };
};
const run = (name, fn) =>
  test(name, { timeout: 160000 }, async () => {
    const ctx = await start(name);
    try {
      ctx.page.setDefaultTimeout(18000);
      await button(ctx.page, "New game").waitFor();
      await fn(ctx);
      assert.deepEqual(ctx.errors, []);
    } catch (e) {
      await ctx.shot(name + "-failure").catch(() => {});
      throw e;
    } finally {
      await ctx.close();
    }
  });
async function fresh(p) {
  await p.keyboard.press("Enter");
  await p.getByLabel("Class").waitFor();
  await p.locator(".creation h1").click();
  await p.keyboard.press("F3");
  await p.keyboard.press("1");
  await p.locator("canvas").waitFor();
  await turn(p, 0);
  await p.keyboard.press(".");
  await turn(p, 1);
}
async function save(p, id) {
  if (id === "quick") await p.keyboard.press("Shift+S");
  else {
    await button(p, "Save game").click();
    const row = slot(p, id);
    const replace = (await row.innerText()).includes("Saved game");
    await row.click();
    if (replace) await button(p, "Confirm save").click();
  }
}
const savedNotice = (p, id) =>
  p.getByText("Saved to " + id + " slot.", { exact: true }).waitFor();
async function refresh(p) {
  await button(p, "Refresh session").click();
  await p.getByText(/Session refreshed/).waitFor();
}
async function protectedSlot(p, id, path, before) {
  if (id === "quick") await p.keyboard.press("Shift+S");
  else await button(p, "Save game").click();
  await p.locator("dialog, [role=status]").first().waitFor();
  await p.locator("main[aria-busy=false]").waitFor();
  const bytes = readFileSync(path);
  console.log(id, "disk", hash(bytes), "turn", JSON.parse(bytes).turn);
  assert.equal(hash(bytes), hash(foreign), "protected save replaced");
  assert.ok(await slot(p, id).isDisabled());
  await p.keyboard.press("Escape");
  assert.deepEqual(await snapshot(p), before);
}
for (const id of ["quick", "alternate"]) {
  run("conflict-reload-" + id, async ({ page: p, run, shot }) => {
    const path = join(run, id + "-save.json"),
      other = id === "quick" ? "alternate" : "quick";
    await fresh(p);
    await save(p, id);
    await savedNotice(p, id);
    const local = readFileSync(path),
      before = await snapshot(p);
    assertNewSave(local, "manual");
    writeFileSync(path, foreign);
    await save(p, id);
    await p.getByText(/save changed/i).waitFor();
    await refresh(p);
    await protectedSlot(p, id, path, before);
    await p.reload();
    await turn(p, 1);
    // The turn is rendered before the app restores keyboard focus on the next frame.
    await p.locator("canvas:focus").waitFor();
    await protectedSlot(p, id, path, before);
    await save(p, other);
    await savedNotice(p, other);
    assert.equal(
      hash(readFileSync(join(run, other + "-save.json"))),
      hash(local),
    );
    await button(p, "Save game").click();
    await button(p, "Refresh slots").click();
    await p.getByText(/Session refreshed/).waitFor();
    await protectedSlot(p, id, path, before);
    await button(p, "Load game").click();
    await shot("protected-" + id);
    await slot(p, id).click();
    await button(p, "Confirm load").click();
    await turn(p, 2);
    const after = await snapshot(p);
    assert.notEqual(after.sessionId, before.sessionId);
    assert.equal(after.revision, "0");
    assert.equal(hash(readFileSync(path)), hash(foreign));
    await p.keyboard.press(".");
    await turn(p, 3);
    await save(p, id);
    await savedNotice(p, id);
    const current = JSON.parse(readFileSync(path));
    assert.equal(current.turn, 3);
    assert.equal(
      hash(readFileSync(join(run, other + "-save.json"))),
      hash(local),
    );
  });
}

async function whileLocked(dir, fn) {
  const child = spawn(
    "powershell.exe",
    [
      "-NoProfile",
      "-NonInteractive",
      "-Command",
      "$s=[IO.File]::Open($env:TEST_SLOT,'Open','ReadWrite','ReadWrite');try{$s.Lock(0,1);[Console]::WriteLine('ready');[Console]::ReadLine()|Out-Null}finally{$s.Dispose()}",
    ],
    {
      windowsHide: true,
      env: { ...process.env, TEST_SLOT: join(dir, "quick-save.lock") },
    },
  );
  const exited = once(child, "exit");
  try {
    const line = await Promise.race([
      once(child.stdout, "data").then(([s]) => s.toString()),
      exited.then(() => ""),
    ]);
    assert.equal(line.trim(), "ready");
    await fn();
  } finally {
    if (child.exitCode === null) child.stdin.end("done\n");
    await exited;
  }
}
run("busy-recovery", async ({ page: p, run, saved, shot }) => {
  await fresh(p);
  for (const mode of ["empty", "same", "changed"]) {
    const before = await snapshot(p);
    const prev = existsSync(saved) ? hash(readFileSync(saved)) : null;
    await whileLocked(run, async () => {
      await save(p, "quick");
      await p.getByText(/session is busy/i).waitFor();
      assert.equal(existsSync(saved) ? hash(readFileSync(saved)) : null, prev);
      if (mode === "changed") writeFileSync(saved, foreign);
    });
    await refresh(p);
    assert.deepEqual(await snapshot(p), before);
    if (mode === "changed") {
      await protectedSlot(p, "quick", saved, before);
      return;
    }
    await save(p, "quick");
    await p.locator("dialog, main[aria-busy=false] .notice").first().waitFor();
    await shot("busy-" + mode);
    assert.ok(existsSync(saved), "save still blocked after lock release");
    await savedNotice(p, "quick");
    const now = JSON.parse(readFileSync(saved));
    assert.equal(now.turn, Number(before.turn));
    assert.deepEqual(await snapshot(p), before);
    console.log(mode, now.turn, now.rng_state.draws, hash(readFileSync(saved)));
    await p.keyboard.press(".");
    await turn(p, now.turn + 1);
  }
});
run("status-filter", async ({ page: p, saved, shot }) => {
  const data = JSON.parse(fixture("loot0"));
  const rock = data.world.entities.entities.find((e) => e.id === 230).payload
    .Item;
  assert.equal(rock.buc, "Blessed");
  rock.buc = "Uncursed";
  writeFileSync(saved, JSON.stringify(data));
  await p.reload();
  await button(p, "Load game").click();
  await slot(p, "quick").click();
  await turn(p, 0);
  for (const status of ["Uncursed", "Cursed"]) {
    for (const tab of ["Pack", "Actions", "Commands"]) {
      if (tab === "Commands") {
        await p.locator("canvas").focus();
        await p.keyboard.press("?");
      } else await button(p, tab).click();
      const menu = tab === "Commands";
      await p
        .getByLabel(menu ? "Filter commands" : "Filter", { exact: true })
        .fill(status);
      const rows = p
        .locator(menu ? "dialog .line" : ".list button")
        .filter({ hasText: /Take rock/i });
      const labels = await rows.allInnerTexts();
      console.log(tab, status, labels);
      if (menu) await shot("search-" + status);
      assert.equal(labels.length, 1);
      assert.match(labels[0], new RegExp("\\b" + status + "\\b", "i"));
      if (menu && status === "Cursed") {
        await rows.click();
        await turn(p, 1);
      } else if (menu) await p.keyboard.press("Escape");
    }
  }
  const r = await view(p);
  assert.equal(r.view.inventory.at(-1).facts.buc, "Cursed");
  assert.equal(r.view.contents[0].facts.buc, "Uncursed");
});

run("save-reply-delayed", async ({ page: p, saved }) => {
  await fresh(p);
  const before = await snapshot(p);
  await p.evaluate(() => {
    const direct = window.fetch.bind(window);
    window.saveCount = 0;
    window.fetch = async (...args) => {
      const result = await direct(...args);
      if (String(args[0]).includes("game_save") && ++window.saveCount === 1) {
        await new Promise((done) => setTimeout(done, 11500));
      }
      return result;
    };
  });
  await save(p, "quick");
  await p.getByText(/reply is delayed/i).waitFor();
  const accepted = hash(readFileSync(saved));
  await refresh(p);
  await p.waitForTimeout(1800);
  assert.equal(await p.evaluate(() => window.saveCount), 1);
  assert.equal(hash(readFileSync(saved)), accepted);
  assert.deepEqual(await snapshot(p), before);
  await p.keyboard.press(".");
  await turn(p, 2);
  await save(p, "quick");
  await savedNotice(p, "quick");
  assert.equal(JSON.parse(readFileSync(saved)).turn, 2);
  assert.equal(await p.evaluate(() => window.saveCount), 2);
});
