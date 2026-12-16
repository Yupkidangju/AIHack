import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
import { start } from "./host.mjs";

test("gp3-public-selection", { timeout: 210000 }, async (t) => {
  const compare = process.env.AIHACK_GP3_COMPARE;
  const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
  if (compare)
    assert.equal(
      hash(
        gunzipSync(
          readFileSync(new URL("./fixtures/gp3.json.gz", import.meta.url)),
        ),
      ),
      hash(readFileSync(join(compare, "gp3.json"))),
    );
  const {
    page: p,
    close,
    errors,
    shot,
    saved,
  } = await start("gp3", undefined, "gp3");
  const key = (k) => p.keyboard.press(k);
  const btn = (name) => p.getByRole("button", { name, exact: true });
  const view = () =>
    p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
  const dialog = p.getByRole("dialog");
  const ready = (n) =>
    p.locator('main[aria-busy=false][data-turn="' + n + '"]').waitFor();
  async function load() {
    if (await dialog.count()) await key("Escape");
    const playing = await p.locator("canvas").count();
    await btn("Load game").click();
    await btn(/Alternate/).click();
    if (playing) await btn("Confirm load").click();
    await ready(0);
    await p.locator("canvas:focus").waitFor();
    return view();
  }
  async function save() {
    await p.locator("main[aria-busy=false]").waitFor();
    assert.equal((await view()).turn, "1", "final choice must execute once");
    await key("Shift+S");
    await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
    const bytes = readFileSync(saved);
    const f = JSON.parse(bytes);
    assert.equal(f.turn, 1);
    return { turn: f.turn, draws: f.rng_state.draws, sha256: hash(bytes) };
  }
  try {
    for (const [name, keys, pattern, source] of [
      ["Identify", ["r", "i", "k"], /^Identify k .* with i /i, "i"],
      ["Dip", ["v", "j", "l"], /^Dip j .* in l /i, "j"],
      ["Wish", ["z", "p", "1"], /^Wish /i, "p"],
      ["Cast", ["Shift+Z", "1", "l"], /^Cast .* East$/i],
      ["Engrave", ["Shift+E", "a", "e"], /^Engrave Elbereth with a /i, "a"],
      ["Apply", ["a", "n", "l"], /^Apply n .* East$/i, "n"],
      ["Throw", ["t", "a", "b"], /^Throw a .* SouthWest$/i, "a"],
      ["Zap", ["z", "b", "1"], /^Zap b .* SouthWest$/i, "b"],
    ]) {
      await t.test(name, async () => {
        const initial = await load();
        const action = initial.view.actions.find((a) => pattern.test(a.label));
        assert.ok(action, "missing " + pattern);
        console.log(name, action.label);
        await key(keys[0]);
        await key(keys[1]);
        const rows = await dialog.locator(".line").allInnerTexts();
        assert.ok(
          rows.length > 0 && rows.some((s) => s.includes(action.label)),
          name + " target absent " + rows.slice(0, 3),
        );
        assert.equal((await view()).revision, initial.revision);
        await key("Escape");
        await p.locator("canvas:focus").waitFor();
        assert.deepEqual(await view(), initial);
        for (const k of keys) await key(k);
        const expected = await save();
        if (compare)
          assert.equal(
            expected.sha256,
            hash(readFileSync(join(compare, name + ".json"))),
          );
        await load();
        await key("?");
        const filter = p.getByLabel("Filter commands");
        await filter.fill(action.label);
        assert.equal(await dialog.locator(".line:enabled").count(), 1);
        await filter.press("Enter");
        assert.deepEqual(await save(), expected);
        await load();
        await btn(name === "Cast" ? "Spells" : "Actions").click();
        await p.getByLabel("Filter", { exact: true }).fill(action.label);
        const visible = p.locator(".list .line:enabled");
        assert.equal(await visible.count(), 1);
        await visible.click();
        assert.deepEqual(await save(), expected);
        if (source) {
          await load();
          const row = p.locator("[data-item=" + source + "]");
          await row.click();
          await key(keys[0]);
          await key("Escape");
          assert.ok(await row.evaluate((b) => b === document.activeElement));
          await row.press("Enter");
          await key(keys[0]);
          await dialog
            .getByText(action.label, { exact: false })
            .first()
            .click();
          assert.deepEqual(await save(), expected);
        }
        console.log(name, expected);
      });
    }
    await t.test("sorted pack filter and repeated item key", async () => {
      const before = await load();
      await p.getByLabel("Sort items").selectOption("name");
      const filter = p.getByLabel("Filter", { exact: true });
      await filter.fill("magic missile");
      await filter.press("Enter");
      assert.equal(await p.locator("[data-item=b]:focus").count(), 1);
      await key("Enter");
      await key("z");
      await shot("gp3-row-zap");
      await key("Escape");
      assert.equal(await p.locator("[data-item=b]:focus").count(), 1);
      await key("Escape");
      await p.locator("canvas:focus").waitFor();
      await key("z");
      await p.keyboard.down("b");
      await p.keyboard.down("b");
      await p.keyboard.up("b");
      assert.deepEqual(await view(), before);
      assert.equal(await dialog.locator(".line").count(), 8);
      await key("Numpad1");
      await save();
    });
    await t.test("ambiguous search and explicit Read target", async () => {
      const before = await load();
      await key("?");
      const filter = p.getByLabel("Filter commands");
      await filter.fill("Identify");
      await filter.press("Enter");
      assert.ok(await dialog.locator(".line:focus").count());
      assert.deepEqual(await view(), before);
      await filter.fill("Read i ");
      await dialog.locator(".line:enabled").click();
      assert.deepEqual(await view(), before);
      await shot("gp3-identify");
      await key("k");
      await save();
    });
    await t.test(
      "same target on a new session, stale revision and duplicate",
      async () => {
        const first = await load();
        const fresh = await load();
        const target = (r) =>
          r.view.actions.find((a) => /^Zap b .* SouthWest$/i.test(a.label))
            .actionId;
        const send = (r, actionId) =>
          p.evaluate(
            (args) => window.__TAURI_INTERNALS__.invoke("game_submit", args),
            {
              header: {
                v: 1,
                sessionId: r.sessionId,
                requestId: r.nextRequestId,
                expectedRevision: r.revision,
              },
              actionId,
              choice: null,
            },
          );
        assert.notEqual(fresh.sessionId, first.sessionId);
        assert.equal(
          (await send(fresh, target(first))).errorCode,
          "InvalidChoice",
        );
        const current = await view();
        assert.deepEqual(current.view, fresh.view);
        const used = await send(current, target(current));
        assert.equal(used.turn, "1");
        assert.equal(
          (await send(current, target(current))).errorCode,
          "Duplicate",
        );
        const after = await view();
        assert.equal(
          (await send(after, target(current))).errorCode,
          "InvalidChoice",
        );
        const final = await view();
        assert.deepEqual(final.view, used.view);
        assert.equal(final.revision, used.revision);
        assert.equal(final.turn, "1");
      },
    );
    assert.deepEqual(errors, []);
  } finally {
    await close();
  }
});
