import test from "node:test";
import assert from "node:assert/strict";
import {parseAgentEvent} from "../src/domain/events.js";
import {applyEvent, reduceSession} from "../src/domain/sessions.js";
function create(eventId, type, seconds = 0, agent = "codex") {
  const at = new Date(Date.parse("2026-01-01T09:00:00.000Z") + seconds * 1000).toISOString();
  return parseAgentEvent({version: 1, eventId, sessionId: "s1",
    agent, source: "cli", type, occurredAt: at}, {receivedAt: at});
}
test("finished turn means ready for review, not task success", () => {
  assert.equal(reduceSession(undefined, create("e1", "turn.finished")).status, "ready");
});
test("duplicates and stale events do not rewind session", () => {
  const session = reduceSession(undefined, create("e2", "turn.started", 2));
  assert.strictEqual(reduceSession(session, create("e2", "turn.started", 2)), session);
  assert.strictEqual(reduceSession(session, create("e1", "input.requested", 1)), session);
});
test("terminal sessions cannot restart", () => {
  const ended = reduceSession(undefined, create("e1", "session.ended", 1));
  assert.strictEqual(reduceSession(ended, create("e2", "turn.started", 2)), ended);
});
test("agent identity remains stable; input Map not mutated", () => {
  const initial = new Map();
  const result = applyEvent(initial, create("e1", "turn.started"));
  assert.equal(initial.size, 0);
  assert.equal(result.get("s1").status, "running");
  assert.throws(() => reduceSession(result.get("s1"), create("e2", "turn.started", 1, "antigravity")));
});
