import test from "node:test";
import assert from "node:assert/strict";
import { join } from "node:path";
import { waitForPort } from "./host.mjs";

test("only poll the known port and tolerate a disappearing path", async () => {
  let count = 0;
  const port = await waitForPort(
    "isolated",
    { exitCode: null },
    Date.now() + 3000,
    (file) => {
      assert.equal(file, join("isolated", "EBWebView", "DevToolsActivePort"));
      count++;
      if (count === 1)
        throw Object.assign(new Error("gone"), { code: "ENOENT" });
      return count === 2 ? "" : "41022\r\n/devtools/browser/test";
    },
  );
  assert.equal(port, "41022");
  assert.equal(count, 3);
});
test("no port, exited app and other errors fail closed", async () => {
  await assert.rejects(
    waitForPort("none", { exitCode: null }, Date.now() + 75, () => "65536"),
    /No isolated/,
  );
  await assert.rejects(
    waitForPort("none", { exitCode: 1 }, Date.now() + 1000),
    /Desktop exited/,
  );
  await assert.rejects(
    waitForPort("none", { exitCode: null }, Date.now() + 1000, () => {
      throw Object.assign(new Error("denied"), { code: "EACCES" });
    }),
    /denied/,
  );
});

test("wait for the complete first line even when its prefix is a valid port", async () => {
  for (const prefix of ["4", "410", "41022\r"]) {
    let reads = 0;
    const port = await waitForPort(
      "isolated",
      { exitCode: null },
      Date.now() + 3000,
      () => (++reads === 1 ? prefix : "41022\n/test"),
    );
    assert.equal(port, "41022");
    assert.equal(reads, 2);
  }
});
