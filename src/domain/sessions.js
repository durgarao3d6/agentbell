/** Pure session reducer; a finished turn does NOT imply task success. */
export const SESSION_STATES = Object.freeze(["discovered", "running", "waiting", "ready", "error", "ended"]);
/**
 * @typedef {Readonly<{id: string, agent: string, source: string, status: string, lastEventId: string, lastOccurredAt: string, updatedAt: string, project?: string}>} Session
 * @param {Session|undefined} previous
 * @param {import("./events.js").AgentEvent} event
 * @returns {Session}
 */
export function reduceSession(previous, event) {
  if (previous && (previous.id !== event.sessionId || previous.agent !== event.agent ||
      previous.source !== event.source)) throw new Error("session identity mismatch");
  if (previous?.status === "ended" || previous?.lastEventId === event.eventId ||
      (previous && event.occurredAt < previous.lastOccurredAt)) return previous;
  const statusByEvent = {
    "session.discovered": "discovered",
    "turn.started": "running",
    "turn.finished": "ready",
    "input.requested": "waiting",
    "error.reported": "error",
    "session.ended": "ended",
  };
  const status = statusByEvent[event.type];
  if (!status) throw new TypeError("unknown event type");
  const project = event.project ?? previous?.project;
  return Object.freeze({
    id: event.sessionId, agent: event.agent, source: event.source,
    ...(project === undefined ? {} : {project}),
    status, lastEventId: event.eventId, lastOccurredAt: event.occurredAt,
    updatedAt: event.receivedAt,
  });
}
/** In-memory teaching reference, NOT durable persistence or full deduplication. */
export function applyEvent(sessions, event) {
  const updated = new Map(sessions);
  updated.set(event.sessionId, reduceSession(updated.get(event.sessionId), event));
  return updated;
}
