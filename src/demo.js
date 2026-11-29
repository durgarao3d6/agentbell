/** Synthetic demo only: does not discover agents, read disk or open IPC. */
import {parseAgentEvent} from "./domain/events.js";
import {applyEvent} from "./domain/sessions.js";
import {buildAttentionQueue} from "./domain/attention.js";
const samples = [
  {eventId: "a1", sessionId: "ag1", agent: "antigravity", source: "desktop", type: "turn.started", project: "example-web"},
  {eventId: "c1", sessionId: "cx1", agent: "codex", source: "cli", type: "input.requested", project: "example-api"},
  {eventId: "a2", sessionId: "ag1", agent: "antigravity", source: "desktop", type: "turn.finished", project: "example-web"},
];
let sessions = new Map();
samples.forEach((sample, index) => {
  const at = new Date(Date.parse("2026-01-01T09:00:00.000Z") + index * 1000).toISOString();
  sessions = applyEvent(sessions, parseAgentEvent({version: 1, ...sample, occurredAt: at}, {receivedAt: at}));
});
console.log(JSON.stringify({synthetic: true, sessions: [...sessions.values()],
  attention: buildAttentionQueue(sessions.values())}, null, 2));
