import test from "node:test";
import assert from "node:assert/strict";
import {buildAttentionQueue} from "../src/domain/attention.js";
const s = (id, status, at = "2026-01-01T09:00:00.000Z") =>
  ({id, status, agent: "codex", source: "cli", lastOccurredAt: at});
test("waiting before errors before ready; running omitted", () => {
  const ids = buildAttentionQueue([s("run", "running"), s("ready", "ready"),
    s("err", "error"), s("wait", "waiting")]).map((x) => x.sessionId);
  assert.deepEqual(ids, ["wait", "err", "ready"]);
});
test("tie break is time then ID, and limits are enforced", () => {
  assert.deepEqual(buildAttentionQueue([s("b", "waiting"), s("a", "waiting")])
    .map((x) => x.sessionId), ["a", "b"]);
  assert.equal(buildAttentionQueue([s("a", "ready")], {limit: 0}).length, 0);
  assert.throws(() => buildAttentionQueue([], {limit: 101}));
});
