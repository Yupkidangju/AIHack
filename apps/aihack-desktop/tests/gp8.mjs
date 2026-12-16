import { start } from "./host.mjs";
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";

async function noticeVisible(p, text) {
  const notice = p.locator(".feed .notice");
  await notice.filter({ hasText: text }).waitFor();
  await p.evaluate(
    () =>
      new Promise((resolve) =>
        requestAnimationFrame(() => requestAnimationFrame(resolve)),
      ),
  );
  assert.ok(
    await notice.evaluate((el) => {
      const box = el.parentElement.getBoundingClientRect(),
        range = document.createRange();
      range.selectNodeContents(el);
      const r = range.getBoundingClientRect();
      return r.top >= box.top - 0.5 && r.bottom <= box.bottom + 0.5;
    }),
    text,
  );
}
async function selectCommand(p, btn, name, keyboard = false) {
  if (keyboard) await p.keyboard.press("Shift+Digit3");
  else await btn("Command directory").click();
  const input = p.getByLabel("Find command or target");
  await input.fill(name);
  await input.press("Enter");
  await p.getByRole("dialog", { name, exact: true }).waitFor();
  await p.locator(".index-row button").first().click();
  await btn("Confirm selection").click();
}
function play(name, run, fixture = name) {
  test("gp8-" + name, { timeout: 90000 }, async () => {
    const {
      page: p,
      shot,
      close,
      saved,
      errors,
    } = await start("gp8-" + name, "gp8-" + fixture);
    const key = (k) => p.keyboard.press(k),
      btn = (name) => p.getByRole("button", { name, exact: true });
    const view = () =>
      p.evaluate(() =>
        window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }),
      );
    const settle = async () => {
      await p.locator("main[aria-busy=false]").waitFor();
      await p.evaluate(async () => {
        await document.fonts.ready;
        await new Promise((r) =>
          requestAnimationFrame(() => requestAnimationFrame(r)),
        );
      });
    };
    const load = async (confirm = false) => {
      await btn("Load game").click();
      await btn(/Quick save/).click();
      if (confirm) await btn("Confirm load").click();
      await p.locator("canvas:focus").waitFor();
      await settle();
    };
    try {
      await p.setViewportSize({ width: 640, height: 480 });
      await load();
      const before = await view();
      const clipped = await run({ p, key, view, shot, btn, before, settle });
      await settle();
      const after = await view();
      assert.equal(after.turn, "1");
      await key("Shift+S");
      await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
      await noticeVisible(p, "Saved to quick slot.");
      if (name === "button") await shot("button-saved");
      const data = readFileSync(saved);
      if (fixture === "overlap") {
        const hash = createHash("sha256").update(data).digest("hex");
        console.log(name, hash);
        assert.equal(
          hash,
          "f35ae9e8490251c161f93266c226808838fa500485d186d7220beed25ff8f718",
        );
        assert.deepEqual(JSON.parse(data).rng_state, { seed: 42, draws: 2 });
      }
      console.log(name, JSON.parse(data).rng_state);
      await load(true);
      const back = await view();
      for (const field of [
        "hud",
        "map",
        "inventory",
        "log",
        "underfoot",
        "overload",
      ])
        assert.deepEqual(back.view[field], after.view[field], field);
      await key("Shift+S");
      await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
      assert.ok(data.equals(readFileSync(saved)));
      if (name === "button") {
        await selectCommand(p, btn, "Wait");
        await p.locator('main[data-turn="2"]').waitFor();
        await noticeVisible(p, "1/1 complete");
        await shot("button-wait");
        assert.equal((await view()).view.prayerLogIndex, undefined);
      }
      assert.deepEqual(errors, []);
      if (clipped) assert.deepEqual(clipped, []);
    } finally {
      await close();
    }
  });
}

for (const path of ["direct", "keys", "button"]) {
  play(
    path,
    async ({ p, key, view, shot, btn, before, settle }) => {
      const conditions = p.getByLabel("Current conditions");
      await conditions.click();
      await key("End");
      await key("ArrowLeft");
      await key("Home");
      await settle();
      assert.deepEqual(await view(), before);
      await key("Escape");
      await p.locator("canvas:focus").waitFor();
      if (path === "direct") await key("p");
      else await selectCommand(p, btn, "Pray", path === "keys");
      await p.locator('main[data-turn="1"]').waitFor();
      const prayed = await view();
      assert.equal(before.view.hud.player.hp, 28);
      assert.equal(prayed.view.hud.player.hp, 20);
      const clipped = [];
      for (const [label, width, height] of [
        ["small", 640, 480],
        ["wide", 1200, 800],
        ["return", 640, 480],
        ["edge1024", 1024, 480],
        ["edge1023", 1023, 480],
        ["back", 640, 480],
      ]) {
        await p.setViewportSize({ width, height });
        await settle();
        assert.deepEqual(await view(), prayed);
        const bounds = await p.locator(".feed").evaluate((feed) => {
          const box = feed.getBoundingClientRect(),
            c = document.querySelector(".conditions");
          const rows = [...feed.children].map((row) => {
            const range = document.createRange();
            range.selectNodeContents(row);
            const r = range.getBoundingClientRect();
            return {
              text: row.innerText,
              top: r.top,
              bottom: r.bottom,
              insideWidth:
                r.left >= box.left - 0.5 &&
                r.right <= box.left + feed.clientWidth + 0.5,
            };
          });
          return {
            top: box.top,
            bottom: box.bottom,
            overflow: c.scrollWidth - c.clientWidth,
            rows,
          };
        });
        if (width === 640) assert.ok(bounds.overflow > 0);
        for (const line of prayed.view.log.filter(
          (l) => !l.startsWith(". turn"),
        ))
          assert.ok(
            bounds.rows.some((r) => r.text === line),
            line,
          );
        for (const pattern of ["luck -1", "7 damage"]) {
          const row = bounds.rows.find((r) => r.text.includes(pattern));
          assert.ok(row);
          console.log(
            path,
            label,
            pattern,
            bounds.top,
            bounds.bottom,
            row.top,
            row.bottom,
            bounds.overflow,
          );
          if (
            !row.insideWidth ||
            row.top < bounds.top - 0.5 ||
            row.bottom > bounds.bottom + 0.5
          )
            clipped.push(label + " " + pattern);
        }
        if (["small", "wide", "return"].includes(label))
          await shot("prayer-" + path + "-" + label);
      }
      if (path !== "direct") {
        await p.locator(".feed").hover();
        await p.mouse.wheel(0, 500);
        await p.waitForFunction(() => {
          const feed = document.querySelector(".feed");
          return feed.scrollTop + feed.clientHeight >= feed.scrollHeight - 1;
        });
        await noticeVisible(p, "1/1 complete · 1 turns");
        if (path === "button") await shot("button-summary");
      }
      await key("Shift+M");
      const hist = await p.locator(".history").innerText();
      assert.match(hist, /luck -1/);
      assert.match(hist, /7 damage/);
      await key("Escape");
      await p.locator(".history").waitFor({ state: "hidden" });
      if (path === "direct") await p.locator("canvas:focus").waitFor();
      return clipped;
    },
    "overlap",
  );
}

play("mix", async ({ p, key, view, shot, btn, before }) => {
  const input = p.getByLabel("Find command or target");
  const rows = p.locator(".index-row button");
  async function topic(name) {
    await btn("Command directory").click();
    await input.fill(name);
    await input.press("Enter");
    await p.getByRole("dialog", { name, exact: true }).waitFor();
  }
  const missing = [];
  for (const [name, word, subject] of [
    ["Drop", "Blessed", "healing potion"],
    ["Quaff", "bLeSsEd", "healing potion"],
    ["Wield", "uncursed", "long sword"],
    ["Wear", "BUC?", "shield"],
    ["Throw", "uncursed long", "long sword"],
    ["Wait", "BUC?", null],
  ]) {
    await topic(name);
    const total = await rows.count();
    await input.fill(word);
    const labels = await rows.allInnerTexts();
    console.log(name, total, word, labels.length, labels[0]);
    if (
      subject
        ? !labels.length || labels.some((l) => !l.includes(subject))
        : labels.length
    )
      missing.push(name);
    if (name === "Quaff") await shot("quaff-filter");
    if (subject === null) {
      await input.press("Enter");
      assert.ok(await input.isVisible());
      assert.equal(await rows.count(), 0);
      assert.equal((await view()).revision, before.revision);
    }
    await input.clear();
    assert.equal(await rows.count(), total);
    await key("Escape");
    await p.getByRole("dialog").waitFor({ state: "hidden" });
    const now = await view();
    for (const k of ["revision", "turn", "sessionId", "view"])
      assert.deepEqual(now[k], before[k]);
  }
  assert.deepEqual(missing, []);
  await topic("Quaff");
  await input.fill("bleSsed heal");
  await rows.first().click();
  await btn("Confirm selection").click();
  await p.locator('main[aria-busy=false][data-turn="1"]').waitFor();
  const result = await view();
  assert.ok(!result.view.inventory.some((i) => i.letter === "e"));
  assert.deepEqual(
    result.view.inventory,
    before.view.inventory.filter((i) => i.letter !== "e"),
  );
});
