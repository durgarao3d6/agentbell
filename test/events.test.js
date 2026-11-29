import test from "node:test";
import assert from "node:assert/strict";
import {parseAgentEvent} from "../src/domain/events.js";
const valid = {version: 1, eventId: "ev1", sessionId: "s1", agent: "codex",
  source: "cli", type: "turn.finished", occurredAt: "2026-01-01T09:00:00.000Z"};
const options = {receivedAt: "2026-01-01T09:00:01.000Z"};
test("valid events are canonical and immutable", () => {
  const result = parseAgentEvent(valid, options);
  assert.equal(result.receivedAt, options.receivedAt);
  assert.equal(result.status, undefined);
  assert.equal(Object.isFrozen(result), true);
});
test("rejects unknown fields, vendor and traversal-like ID", () => {
  assert.throws(() => parseAgentEvent({...valid, transcript: "secret"}, options));
  assert.throws(() => parseAgentEvent({...valid, agent: "other"}, options));
  assert.throws(() => parseAgentEvent({...valid, sessionId: "../secret"}, options));
});
test("rejects invalid dates and labels", () => {
  assert.throws(() => parseAgentEvent({...valid, occurredAt: "2026-02-31T09:00:00.000Z"}, options));
  assert.throws(() => parseAgentEvent({...valid, project: "bad\nname"}, options));
  assert.throws(() => parseAgentEvent({...valid, project: "x".repeat(161)}, options));
});
test("rejects accessor payloads without invoking getters", () => {
  const payload = {...valid};
  let invoked = false;
  Object.defineProperty(payload, "project", {get() {invoked = true;}});
  assert.throws(() => parseAgentEvent(payload, options));
  assert.equal(invoked, false);
});
