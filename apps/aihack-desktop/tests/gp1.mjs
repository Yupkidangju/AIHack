import test from "node:test";
import assert from "node:assert/strict";
import { start } from "./host.mjs";
test("gp1-input-ownership", async () => {
  const { page: p, shot, errors, close } = await start("gp1");
  const key = (k) => p.keyboard.press(k),
    turn = (n) =>
      p.locator('main[aria-busy=false][data-turn="' + n + '"]').waitFor();
  const view = () =>
    p.evaluate(() => window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }));
  try {
    const newGame = p.getByRole("button", { name: "New game" });
    await newGame.click();
    await p.locator(".seed input").focus();
    await key("Escape");
    await newGame.waitFor();
    assert.equal(await p.locator("canvas").count(), 0);
    await newGame.click();
    await p.getByLabel("Class").selectOption({ label: "Knight" });
    await p.getByRole("button", { name: /Begin adventure/ }).click();
    const canvas = p.locator("canvas");
    await turn(0);
    await p.locator("canvas:focus").waitFor();
    const before = await view();
    for (const focus of ["Filter", "Inspect", "History"]) {
      if (focus === "Filter") {
        await key("i");
        await p.getByLabel("Filter", { exact: true }).focus();
      } else if (focus === "Inspect") {
        await key("Shift+I");
        await p.locator(".lookmode").waitFor();
      } else {
        await key("Shift+M");
        await p.locator(".history").waitFor();
      }
      await p.keyboard.down("ArrowRight");
      await key("Escape");
      await p.locator("canvas:focus").waitFor();
      await p.keyboard.down("ArrowRight");
      await p.keyboard.up("ArrowRight");
      await p.evaluate(
        () =>
          new Promise((done) =>
            requestAnimationFrame(() => requestAnimationFrame(() => done())),
          ),
      );
      await p.locator("main[aria-busy=false]").waitFor();
      const current = await view();
      console.log(focus, current.turn, current.view.map.player);
      assert.equal(current.turn, "0", focus);
      assert.deepEqual(current, before);
    }
    await key("Numpad7");
    await turn(1);
    await key("n");
    await turn(2);
    assert.deepEqual((await view()).view.map.player, before.view.map.player);
    await p.keyboard.down("ArrowRight");
    await turn(3);
    await p.keyboard.down("ArrowRight");
    await turn(4);
    await p.keyboard.up("ArrowRight");
    const b = await canvas.boundingBox();
    await canvas.click({ position: { x: b.width / 2 - 29, y: b.height / 2 } });
    await turn(5);
    assert.equal((await view()).view.map.player.x, 9);
    await shot("gp1-focus");
    assert.deepEqual(errors, []);
  } finally {
    await close();
  }
});

// 실제 WebView2에서 동일 키를 놓지 않고 다시 down하여 repeat를 발생시킨다.
function responsive(name, width, run) {
  test("gp1-a62-" + name, async () => {
    const { page: p, shot, close, errors } = await start("a62-" + name);
    const button = (name) => p.getByRole("button", { name, exact: true });
    const filter = p.getByLabel("Filter", { exact: true });
    const resize = (width) => p.setViewportSize({ width, height: 600 });
    const key = (k) => p.keyboard.press(k);
    const turn = (n) =>
      p.locator('main[aria-busy=false][data-turn="' + n + '"]').waitFor();
    const state = async (label) => {
      await p.evaluate(
        () =>
          new Promise((done) =>
            requestAnimationFrame(() => requestAnimationFrame(() => done())),
          ),
      );
      await p.locator("main[aria-busy=false]").waitFor();
      const s = await p.evaluate(async () => {
        const g = await window.__TAURI_INTERNALS__.invoke("game_view", {
          v: 1,
        });
        return {
          width: innerWidth,
          area: document.querySelector(".workspace").dataset.area,
          visible: document.querySelector("canvas").getClientRects().length > 0,
          focus:
            document.activeElement.getAttribute("aria-label") ||
            document.activeElement.tagName,
          text: document.querySelector('[aria-label="Filter"]').value,
          game: {
            turn: g.turn,
            request: g.nextRequestId,
            revision: g.revision,
            pos: g.view.map.player,
          },
        };
      });
      console.log(name, label, JSON.stringify(s));
      return s;
    };
    try {
      await resize(width);
      await button("New game").click();
      await p.getByLabel("Class").selectOption({ label: "Knight" });
      await button(/Begin adventure/).click();
      await p.locator("canvas:focus").waitFor();
      await turn(0);
      await run({ p, button, filter, resize, key, turn, state, shot });
      assert.deepEqual(errors, []);
    } finally {
      await close();
    }
  });
}
for (const width of [1024, 1023, 640]) {
  responsive(
    "filter-" + width,
    width,
    async ({ p, filter, key, state, shot }) => {
      await key("i");
      await filter.click();
      await filter.fill("sword");
      await filter.focus();
      const before = await state("search");
      assert.equal(before.focus, "Filter");
      assert.equal(before.text, "sword");
      await p.keyboard.down("ArrowRight");
      await key("Escape");
      const esc = await state("escape");
      await p.keyboard.down("ArrowRight");
      await p.keyboard.up("ArrowRight");
      const repeat = await state("old-repeat");
      await key("l");
      const fresh = await state("new-l");
      await shot("filter-" + width);
      for (const s of [esc, repeat]) {
        assert.deepEqual(s.game, before.game);
        assert.equal(s.visible, true);
        assert.equal(s.focus, "Dungeon map");
        assert.equal(s.text, "sword");
      }
      assert.equal(fresh.text, "sword");
      assert.equal(fresh.focus, "Dungeon map");
      assert.equal(fresh.game.turn, "1");
      assert.equal(+fresh.game.request, +before.game.request + 1);
      assert.deepEqual(fresh.game.pos, { x: 9, y: 4 });
    },
  );
}
for (const [tab, code] of [
  ["Kit", "ArrowRight"],
  ["Character", "Numpad2"],
]) {
  responsive("hidden-" + tab, 800, async ({ p, button, state, turn, shot }) => {
    await button(tab).click();
    const start = await state("tab");
    assert.equal(start.visible, false);
    assert.equal(start.area, tab);
    for (const input of [code, "Numpad5"]) {
      await p.keyboard.down(input);
      const first = await state("first-" + input);
      await p.keyboard.down(input);
      const repeat = await state("repeat-" + input);
      await p.keyboard.up(input);
      await shot("hidden-" + tab + "-" + input);
      assert.equal(first.visible, false);
      assert.equal(repeat.visible, false);
      assert.deepEqual(repeat.game, first.game);
      assert.deepEqual(first.game, start.game);
    }
    await button("Map").click();
    await p.locator("canvas").focus();
    for (const [i, input] of ["ArrowRight", "Numpad5"].entries()) {
      await p.keyboard.down(input);
      await turn(2 * i + 1);
      await p.keyboard.down(input);
      await turn(2 * i + 2);
      await p.keyboard.up(input);
    }
    const end = await state("map");
    assert.deepEqual(end.game.pos, { x: 10, y: 4 });
    assert.equal(+end.game.request, +start.game.request + 4);
  });
}
responsive(
  "shrink",
  1100,
  async ({ p, filter, resize, key, turn, state, shot }) => {
    for (let i = 1; i <= 4; i++) {
      await key("l");
      await turn(i);
    }
    await key("i");
    await filter.focus();
    await key("Escape");
    await p.locator("canvas:focus").waitFor();
    await p.keyboard.down("ArrowLeft");
    await turn(5);
    const before = await state("before");
    assert.equal(before.area, "Kit");
    assert.equal(before.visible, true);
    assert.deepEqual(before.game.pos, { x: 11, y: 4 });
    await resize(800);
    const small = await state("hidden");
    assert.equal(small.visible, false);
    await p.keyboard.down("ArrowLeft");
    const repeat = await state("hidden-repeat");
    await shot("shrink");
    await resize(1100);
    await p.keyboard.down("ArrowLeft");
    const wide = await state("wide-repeat");
    await p.keyboard.up("ArrowLeft");
    assert.equal(wide.visible, true);
    for (const s of [small, repeat, wide])
      assert.deepEqual(s.game, before.game);
    await key("ArrowLeft");
    await turn(6);
    const fresh = await state("new-left");
    assert.deepEqual(fresh.game.pos, { x: 10, y: 4 });
    assert.equal(+fresh.game.request, +before.game.request + 1);
  },
);
// 숨겨진 동안 키 이벤트가 없어도 창 크기 변경 자체가 종전 누름을 끝내야 한다.
responsive(
  "resize-without-key",
  1100,
  async ({ p, key, state, turn, resize, filter }) => {
    await key("i");
    await filter.focus();
    await key("Escape");
    await p.locator("canvas:focus").waitFor();
    await p.keyboard.down("Numpad5");
    await turn(1);
    const before = await state("wait");
    await resize(800);
    assert.equal((await state("hidden")).visible, false);
    await resize(1100);
    await p.locator("canvas").waitFor();
    await p.keyboard.down("Numpad5");
    await p.keyboard.up("Numpad5");
    assert.deepEqual((await state("repeat-after-resize")).game, before.game);
  },
);
