import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { once } from "node:events";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { promisify } from "node:util";
import { start } from "./host.mjs";

// Each launch uses an independent profile. Only the quick slot crosses processes.
for (const turn of [1, 2]) {
  const {
    page: p,
    close,
    errors,
    child,
    saved,
    shot,
  } = await start(
    "portable-" + turn,
    undefined,
    undefined,
    process.argv[2],
    process.cwd(),
  );
  try {
    p.setDefaultTimeout(20000);
    await p.getByRole("button", { name: /^Load game/ }).click();
    await p.getByRole("button", { name: /Quick save/ }).click();
    await p.locator("canvas:focus").waitFor();
    await p
      .locator('main[data-turn="' + turn + '"][aria-busy=false]')
      .waitFor();
    assert.match(await p.locator(".gear").innerText(), /long sword/i);
    if (turn === 1) {
      await p.keyboard.press("ArrowRight");
      await p.locator('main[data-turn="2"][aria-busy=false]').waitFor();
      await p.keyboard.press("Shift+S");
      await p.getByText("Saved to quick slot.", { exact: true }).waitFor();
    }
    assert.equal(JSON.parse(readFileSync(saved)).turn, 2);
    await shot("portable-" + turn);
    assert.deepEqual(errors, []);
    const exit = once(child, "exit", { signal: AbortSignal.timeout(30000) });
    await promisify(execFile)(
      join(
        process.env.SystemRoot,
        "System32/WindowsPowerShell/v1.0/powershell.exe",
      ),
      [
        "-NoProfile",
        "-Command",
        "if (-not (Get-Process -Id " +
          child.pid +
          ").CloseMainWindow()) { exit 1 }",
      ],
      { windowsHide: true },
    );
    assert.deepEqual(await exit, [0, null]);
    console.log("Desktop load", turn, "window close OK");
  } finally {
    await close();
  }
}
