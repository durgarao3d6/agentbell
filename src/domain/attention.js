/** Bounded deterministic read model; never authorizes an agent action. */
const priorities = Object.freeze({waiting: 0, error: 1, ready: 2});
export function buildAttentionQueue(sessions, {limit = 25} = {}) {
  if (!Number.isSafeInteger(limit) || limit < 0 || limit > 100) {
    throw new RangeError("limit must be 0-100");
  }
  const selected = [];
  for (const session of sessions) {
    if (!Object.hasOwn(priorities, session.status)) continue;
    selected.push(session);
    if (selected.length > 10000) throw new RangeError("too many sessions");
  }
  selected.sort((a, b) => priorities[a.status] - priorities[b.status] ||
    a.lastOccurredAt.localeCompare(b.lastOccurredAt) || a.id.localeCompare(b.id));
  return Object.freeze(selected.slice(0, limit).map((session) => Object.freeze({
    sessionId: session.id, agent: session.agent, source: session.source,
    status: session.status,
    ...(session.project === undefined ? {} : {project: session.project}),
  })));
}
