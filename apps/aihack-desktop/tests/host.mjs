import { chromium } from "playwright-core";
import { spawn } from "node:child_process";
import {
  existsSync,
  readFileSync,
  mkdtempSync,
  mkdirSync,
  writeFileSync,
} from "node:fs";
import { gunzipSync } from "node:zlib";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as delay } from "node:timers/promises";
export const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const target = resolve(
  process.env.CARGO_TARGET_DIR || join(root, "src-tauri", "target"),
);
const exe = join(
  target,
  process.env.AIHACK_PROFILE || "release",
  "aihack-desktop.exe",
);
const batch =
  process.env.AIHACK_TEST_BATCH || "run-" + process.pid + "-" + Date.now();
if (!/^[a-zA-Z0-9_-]+$/.test(batch)) throw Error("Invalid test batch");
const logs = resolve(root, "../../target/v04/P8/webview", batch);
// WebView2는 시작 중 임시 하위 폴더를 교체한다. 포트 파일 이외의 디렉터리는 열지 않는다.
export async function waitForPort(
  profile,
  child,
  deadline,
  read = readFileSync,
) {
  const file = join(profile, "EBWebView", "DevToolsActivePort");
  while (Date.now() < deadline) {
    if (child.exitCode !== null || child.signalCode != null)
      throw Error("Desktop exited before WebView2 was ready");
    try {
      const value = /^(\d{1,5})\r?\n/.exec(read(file, "utf8"))?.[1];
      if (value && Number(value) > 0 && Number(value) <= 65535) return value;
    } catch (error) {
      if (error.code !== "ENOENT") throw error;
    }
    await delay(Math.min(150, Math.max(0, deadline - Date.now())));
  }
  throw Error("No isolated WebView2 debug endpoint");
}

export async function start(name, fixture, alternate, saveDir, cwd) {
  mkdirSync(logs, { recursive: true });
  const run = mkdtempSync(join(logs, name + "-"));
  const profile = join(run, "profile"),
    saved = join(saveDir ?? run, "quick-save.json");
  if (fixture)
    writeFileSync(
      saved,
      gunzipSync(
        readFileSync(join(root, "tests/fixtures/" + fixture + ".json.gz")),
      ),
    );
  if (alternate)
    writeFileSync(
      join(run, "alternate-save.json"),
      gunzipSync(
        readFileSync(join(root, "tests/fixtures/" + alternate + ".json.gz")),
      ),
    );
  const env = {
    ...process.env,
    WEBVIEW2_USER_DATA_FOLDER: profile,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:
      "--remote-debugging-port=0 --remote-debugging-address=127.0.0.1 --no-first-run",
  };
  if (!existsSync(exe)) throw Error("Build Desktop first: " + exe);
  const child = spawn(exe, ["--save-dir", saveDir ?? run], {
    windowsHide: true,
    env,
    cwd: cwd ?? run,
    stdio: ["ignore", "ignore", "pipe"],
  });
  child.stderr.on("data", (x) => console.log(String(x).slice(-350)));
  let browser;
  async function close() {
    await browser?.close().catch(() => {});
    if (child.exitCode === null) child.kill();
    await delay(250);
  }
  try {
    const deadline = Date.now() + 90000;
    const port = await waitForPort(profile, child, deadline);
    browser = await chromium.connectOverCDP("http://127.0.0.1:" + port, {
      timeout: Math.max(1, Math.min(15000, deadline - Date.now())),
    });
    let page;
    while (!page && Date.now() < deadline) {
      page = browser
        .contexts()
        .flatMap((c) => c.pages())
        .find((p) => p.url().startsWith("http://tauri.localhost/"));
      if (!page) await delay(150);
    }
    if (!page) throw Error("Main page not found");
    page.setDefaultTimeout(7500);
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    page.on("console", (m) => {
      if (m.type() === "error") errors.push(m.text().slice(0, 220));
    });
    const shot = async (label) => {
      await page.evaluate(() => document.fonts.ready.then(() => true));
      await delay(160);
      await page.screenshot({ path: join(logs, label + ".png") });
    };
    await page.locator("main").waitFor();
    await page.bringToFront();
    return { page, shot, close, run, saved, errors, child };
  } catch (e) {
    await close();
    throw e;
  }
}
