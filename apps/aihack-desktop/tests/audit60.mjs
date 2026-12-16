import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync as read } from "node:fs";
import { start } from "./host.mjs";
function play(name, fn, fixture) {
  test(name, { timeout: 140000 }, async () => {
    const { page: p, close, errors, shot, saved } = await start(name, fixture);
    const key = (k) => p.keyboard.press(k);
    const btn = (name) => p.getByRole("button", { name, exact: true });
    const view = () =>
      p.evaluate(() =>
        window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }),
      );
    const turn = (n) =>
      p.locator('main[aria-busy=false][data-turn="' + n + '"]').waitFor();
    const menu = () => p.getByRole("dialog").waitFor();
    const fresh = async (role = "Knight") => {
      await btn("New game").click();
      await p.getByLabel("Class").selectOption({ label: role });
      await p.locator(".creation h1").click();
      await p.keyboard.press("F3");
      await btn(/Begin adventure/).click();
      await p.locator("canvas:focus").waitFor();
      await turn(0);
    };
    const save = async () => {
      await key("Shift+S");
      await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
      return read(saved);
    };
    try {
      await fn({ p, key, btn, view, turn, menu, fresh, save, shot });
      assert.deepEqual(errors, []);
    } finally {
      await close();
    }
  });
}
play(
  "a60-overload",
  async ({ p, key, turn, fresh, menu, view, save, shot }) => {
    await fresh();
    const keys = read(
      new URL("../../../tests/fixtures/v04_p6/win.keys", import.meta.url),
      "utf8",
    )
      .split(/\r?\n/)[0]
      .split(" ")[2];
    let count = 0,
      selecting = false;
    for (const k of keys + "ll") {
      await key(k);
      if (!selecting && "weoq".includes(k)) {
        await menu();
        selecting = true;
      } else {
        await turn(++count);
        selecting = false;
      }
    }
    const box = p.locator("canvas");
    await box.hover({ position: { x: 20, y: 20 } });
    assert.match(
      await p.locator("main").innerText(),
      /Underfoot.*food ration/i,
    );
    await key(",");
    await turn(35);
    await key("ArrowRight");
    await turn(36);
    await key(",");
    await turn(37);
    const r = await view();
    assert.equal(r.view.inventory.length, 5);
    assert.match(r.view.log.join(" "), /pickup.*e.*healing potion.*160\/140/i);
    await key("Numpad3");
    assert.match(await p.locator(".notice").innerText(), /160\/140.*20.*drop/i);
    assert.deepEqual(await view(), r);
    const bytes = await save();
    await p.reload();
    await p.locator("canvas:focus").waitFor();
    await key("h");
    assert.match(await p.locator(".notice").innerText(), /160\/140/i);
    assert.deepEqual(await save(), bytes);
    await p.setViewportSize({ width: 640, height: 480 });
    await p.locator("footer .overloaded").waitFor();
    assert.ok(
      await p
        .locator("footer .overloaded")
        .evaluate(
          (el) =>
            el.getBoundingClientRect().right <= window.innerWidth &&
            el.getBoundingClientRect().bottom <= window.innerHeight,
        ),
    );
    await shot("a60-heavy");
    await key("q");
    await menu();
    await key("e");
    await turn(38);
    await key("ArrowLeft");
    await turn(39);
    assert.equal((await view()).view.overload, null);
    await p.getByRole("button", { name: "Load game", exact: true }).click();
    await p.getByRole("button", { name: /Quick save/ }).click();
    await p.getByRole("button", { name: "Confirm load", exact: true }).click();
    await turn(37);
    await p.locator("canvas:focus").waitFor();
    await key("d");
    await menu();
    await key("a");
    await turn(38);
    assert.equal((await view()).view.hud.campaign.carriedWeight, 120);
    await key("h");
    await turn(39);
  },
);
play("a60-corner", async ({ p, key, turn, fresh, view }) => {
  await fresh();
  for (const [i, k] of ["Numpad7", "Numpad4", "Numpad7"].entries()) {
    await key(k);
    await turn(i + 1);
  }
  const r = await view();
  for (const k of ["Numpad3", "PageDown", "n"]) {
    await key(k);
    assert.match(
      await p.locator(".notice").innerText(),
      /diagonal.*(creature|pony)/i,
    );
    assert.deepEqual(await view(), r);
  }
  const canvas = p.locator("canvas");
  await canvas.click({
    position: await canvas.evaluate((e) => ({
      x: e.clientWidth / 2 + 29,
      y: e.clientHeight / 2 + 29,
    })),
  });
  assert.deepEqual(await view(), r);
  assert.match(await p.locator(".notice").innerText(), /diagonal.*creature/i);
  await key("Numpad2");
  await turn(4);
});
play("a60-wand", async ({ p, key, turn, menu, fresh, view }) => {
  await fresh("Mage");
  await key("z");
  await menu();
  await key("b");
  const rows = await p.locator("dialog .line").allInnerTexts();
  assert.equal(rows.length, 8);
  assert.ok(rows.every((s) => /magic missile/i.test(s)));
  const initial = await view();
  await key("Escape");
  assert.deepEqual(await view(), initial);
  await key("z");
  await menu();
  await p
    .locator("dialog")
    .getByRole("button", { name: /magic missile/i })
    .click();
  assert.equal(await p.locator("dialog .line").count(), 8);
  await key("Numpad1");
  await turn(1);
  assert.equal(
    (await view()).view.inventory.find((i) => i.letter === "b").facts.uses,
    2,
  );
  await key("z");
  await menu();
  await key("c");
  const choice = p.getByRole("button", {
    name: /zap c wand of sleep NorthEast/i,
  });
  await choice.click();
  await turn(2);
  const items = (await view()).view.inventory;
  assert.equal(items.find((i) => i.letter === "b").facts.uses, 2);
  assert.equal(items.find((i) => i.letter === "c").facts.uses, 5);
});
play("a60-pile", async ({ p, key, turn, menu, fresh, view, shot }) => {
  await fresh();
  for (const [i, k] of ["b", "a"].entries()) {
    await key("d");
    await menu();
    await key(k);
    await turn(i + 1);
  }
  const r = await view();
  assert.equal(r.view.actions.filter((x) => x.kind === "Pickup").length, 2);
  await key(",");
  await menu();
  await shot("a60-pile");
  await key("Escape");
  assert.deepEqual(await view(), r);
  await p.getByRole("button", { name: /Underfoot/ }).click();
  await menu();
  await p.getByRole("button", { name: /pickup.*leather armor/i }).click();
  await turn(3);
  const next = await view();
  assert.ok(next.view.inventory.some((i) => i.name === "leather armor"));
  assert.ok(!next.view.inventory.some((i) => i.name === "long sword"));
  assert.match(
    next.view.log.join(" "),
    /drop.*long sword.*pickup.*leather armor/i,
  );
});
play("a60-equipped", async ({ p, key, turn, menu, fresh, view }) => {
  await fresh();
  await key("e");
  await menu();
  await key("b");
  await turn(1);
  await p.locator("[data-item=b]").click();
  await menu();
  assert.match(await p.locator("dialog").innerText(), /take off body armor/i);
  await p.getByRole("button", { name: /take off body armor/i }).click();
  await turn(2);
  assert.ok(
    !(await view()).view.inventory.find((i) => i.letter === "b").equipped,
  );
});
play("a60-pray", async ({ p, key, turn, menu, fresh, view, btn, shot }) => {
  await fresh();
  await key("p");
  await turn(1);
  const r = await view();
  assert.match(await p.locator("main").innerText(), /luck \+1/);
  await key("p");
  assert.match(await p.locator(".notice").innerText(), /19.*99/);
  assert.deepEqual(await view(), r);
  await key("?");
  await menu();
  await p.getByLabel("Filter commands").fill("pray");
  const disabled = p.getByRole("button", { name: /Pray.*19.*99/ });
  assert.ok(await disabled.isDisabled());
  await key("Escape");
  for (let n = 2; n <= 20; n++) {
    await key(".");
    await turn(n);
  }
  assert.match(await p.locator("main").innerText(), /risk.*80/i);
  await key("?");
  await menu();
  await p.getByLabel("Filter commands").fill("pray");
  assert.match(await p.locator("dialog").innerText(), /risk.*80/i);
  await shot("a60-pray");
  await btn(/Pray.*risk/i).click();
  await turn(21);
  const v = (await view()).view;
  assert.equal(v.hud.player.hp, 25);
  assert.equal(v.hud.campaign.godAnger, 1);
  assert.match(v.log.join(" "), /3 damage/);
  assert.match(v.log.join(" "), /luck -1/);
});

// 동기화 경계만 제어한다. 일반 입력의 긴 재현은 webview.mjs의 discovery에서 확인한다.
play("a60-door-next-frame", async ({ p, key, turn, menu, fresh, view }) => {
  await fresh();
  for (const [i, k] of [..."lllllj"].entries()) {
    await key(k);
    await turn(i + 1);
  }
  await key("o");
  await menu();
  await p.evaluate(() => {
    const root = document.querySelector("main");
    const ready = new MutationObserver(() => {
      if (
        root.dataset.turn !== "7" ||
        root.getAttribute("aria-busy") !== "false"
      )
        return;
      ready.disconnect();
      document.querySelector("canvas").dispatchEvent(
        new KeyboardEvent("keydown", {
          key: "l",
          code: "KeyL",
          bubbles: true,
          cancelable: true,
        }),
      );
    });
    ready.observe(root, { attributes: true });
  });
  await key("l");
  await p.waitForFunction(
    () =>
      document.querySelector("main").dataset.turn === "8" ||
      document.querySelector(".notice")?.innerText.includes("closed door"),
  );
  assert.equal((await view()).turn, "8", await p.locator(".feed").innerText());
});

async function loadFixture(p, btn) {
  await btn("Load game").click();
  await btn(/Quick save/).click();
  await p.locator("canvas:focus").waitFor();
}

play(
  "a61-swords",
  async ({ p, key, view, turn, menu, btn, shot }) => {
    await loadFixture(p, btn);
    const before = await view();
    const names = ["long sword x1 +0 Uncursed", "long sword x1 +3 Uncursed"];
    for (const name of names)
      assert.ok((await p.locator(".underfoot").innerText()).includes(name));
    await key(",");
    await menu();
    for (const name of names)
      assert.ok((await p.locator("dialog").innerText()).includes(name));
    await shot("swords");
    await key("Escape");
    await p.locator("canvas:focus").waitFor();
    assert.deepEqual(await view(), before);
    await key(",");
    await menu();
    await p.getByRole("button", { name: /Pickup long sword x1 \+3/ }).click();
    await turn(1);
    const v = (await view()).view;
    assert.equal(v.inventory.at(-1).facts.bonus, 3);
    assert.deepEqual(v.underfoot, [names[0]]);
  },
  "a61-pair",
);

play(
  "a61-shop",
  async ({ p, key, view, turn, menu, btn, shot, save }) => {
    await loadFixture(p, btn);
    for (let i = 1; i <= 3; i++) {
      const name = i === 3 ? "murky potion" : "food ration";
      await key("?");
      await menu();
      await p.getByLabel("Filter commands").fill("Buy " + name);
      await p.locator("dialog .line").first().click();
      await turn(i);
      const v = (await view()).view;
      const receipt = v.log.filter((x) => x.startsWith("+ pickup")).at(-1);
      assert.ok(
        receipt.startsWith(
          "+ pickup " + (i === 3 ? "f " : "d ") + name + " x1 (+20 wt",
        ),
        receipt,
      );
      assert.equal(
        v.inventory.find((x) => x.name === "food ration").quantity,
        Math.min(i + 1, 3),
      );
    }
    const log = (await view()).view.log;
    await save();
    await key("Shift+M");
    await p.locator(".history").waitFor();
    const history = await p.locator(".history").innerText();
    assert.match(history, /pickup f murky potion x1/);
    assert.doesNotMatch(history, /pickup d food ration x2|potion of cure/i);
    await shot("purchases");
    await p.reload();
    await p.locator("canvas:focus").waitFor();
    assert.deepEqual((await view()).view.log, log);
  },
  "a61-shop",
);
