import assert from "node:assert/strict";

// 화면 변경 콜백 안에서 포커스를 넘긴다. 외부 폴링과 IPC 지연은 신호 시점을 결정하지 않는다.
export async function interruptAt(page, target, nextCount, begin) {
  await page.locator("canvas").focus();
  await page.evaluate((goal) => {
    const frame = document.createElement("iframe");
    frame.style.cssText = "position:fixed;top:0;left:0;width:1px;height:1px";
    document.body.appendChild(frame);
    const main = document.querySelector("main");
    const trace = [];
    const log = (type, data) => trace.push([performance.now(), type, data]);
    const original = window.fetch;
    window.fetch = function (...args) {
      if (String(args[0]).includes("game_submit")) {
        const body = args[1]?.body ?? "";
        const text =
          typeof body === "string" ? body : new TextDecoder().decode(body);
        log("send", text.match(/flow:[a-zA-Z0-9/,-]+/)?.[0] ?? "other");
      }
      return original.apply(window, args);
    };
    const lost = (e) => {
      if (e.target === window) log("blur", e.isTrusted);
    };
    window.addEventListener("blur", lost, true);
    let seen = Number(main.dataset.turn);
    const observer = new MutationObserver(() => {
      const n = Number(main.dataset.turn);
      if (main.getAttribute("aria-busy") !== "false" || n === seen) return;
      seen = n;
      log("render", n);
      if (n === goal) {
        log("focus", n);
        frame.contentWindow.focus();
      }
    });
    observer.observe(main, {
      attributes: true,
      attributeFilter: ["aria-busy", "data-turn"],
    });
    window.motionProbe = {
      trace,
      finish() {
        observer.disconnect();
        window.fetch = original;
        window.removeEventListener("blur", lost, true);
        frame.remove();
        return trace;
      },
    };
  }, target);
  let trace;
  try {
    await begin();
    await page.waitForFunction(
      () =>
        window.motionProbe.trace.some(
          ([, type, arg]) => type === "send" && arg === "flow:stop",
        ),
      null,
      { timeout: 5000 },
    );
    await page.waitForTimeout(450);
  } finally {
    trace = await page.evaluate(() => window.motionProbe.finish());
    console.log("stop trace", target, JSON.stringify(trace));
  }
  const signal = trace.findIndex(
    ([, kind, value]) => kind === "blur" && value === true,
  );
  assert.ok(signal >= 2);
  assert.deepEqual(trace[signal - 1].slice(1), ["focus", target]);
  assert.deepEqual(trace[signal - 2].slice(1), ["render", target]);
  const sent = trace.filter(([, t]) => t === "send");
  assert.equal(sent.length, nextCount + 2);
  assert.equal(
    sent.filter(([, , a]) => a.startsWith("flow:next-")).length,
    nextCount,
  );
  assert.deepEqual(
    trace
      .slice(signal + 1)
      .filter(([, t]) => t === "send")
      .map(([, , a]) => a),
    ["flow:stop"],
  );
  const v = await page.evaluate(() =>
    window.__TAURI_INTERNALS__.invoke("game_view", { v: 1 }),
  );
  assert.equal(v.turn, String(target));
  assert.equal(v.progress?.next, null);
  await page.locator("canvas").focus();
}
