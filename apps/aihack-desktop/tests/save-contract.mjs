import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";

// 과거 표본 해시와 tests/candidate_saves.rs의 시드 42 기사 입력을 각각 고정한다.
const baselines = {
  manual: {
    fixture: "local-turn1",
    legacy: "44394052fd1706ad7186d17c9e406530faa935ec97492e542c36c9e899649735",
    current: "e70df759983df29e2efb33a0af68800bae2e78b19ff240cefda1e0c39924dc76",
  },
  equipped: {
    fixture: "gp9-legacy-turn4",
    legacy: "00e24dcfed8919e03ceb84d2e42052435f49fd4efd68304b9c559d6fc4baf581",
    current: "20f54a6cab9ea66a41e51688bef4ea59f0f9293051d8cad7cae8e29ebb5fbae7",
  },
};
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");

export function assertNewSave(bytes, policy) {
  const ref = baselines[policy];
  const original = gunzipSync(
    readFileSync(
      new URL("./fixtures/" + ref.fixture + ".json.gz", import.meta.url),
    ),
  );
  assert.equal(hash(original), ref.legacy);
  const expected = JSON.parse(original);
  assert.ok(!Object.hasOwn(expected, "journal"));
  expected.journal = {
    conduct: { known: true, meals: 0, kills: 0 },
    bindings: {},
    notes: [],
    objects: {},
    pets: {},
    appearances: {},
    hide_aliases: false,
  };
  assert.ok(!Object.hasOwn(expected.world, "abilities"));
  if (policy === "equipped") {
    expected.world.abilities = {
      modern: true,
      awakened: false,
      mount: null,
      face: 0,
      wolf: 0,
    };
  }
  assert.deepEqual(JSON.parse(bytes), expected, policy + " state and policy");
  assert.equal(hash(bytes), ref.current, policy + " Rust serialization");
}
