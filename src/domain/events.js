/**
 * Strict event boundary. Transport MUST cap raw bytes before JSON decoding.
 * @typedef {Readonly<{version: 1, eventId: string, sessionId: string, agent: string, source: string, type: string, occurredAt: string, receivedAt: string, project?: string}>} AgentEvent
 */
export const AGENTS = Object.freeze(["antigravity", "codex", "claude"]);
export const EVENT_TYPES = Object.freeze(["session.discovered", "turn.started", "turn.finished", "input.requested", "error.reported", "session.ended"]);
const sources = new Set(["desktop", "cli", "vscode", "unknown"]);
const fields = new Set(["version", "eventId", "sessionId", "agent", "source", "type", "occurredAt", "project"]);
const idPattern = /^[A-Za-z0-9][A-Za-z0-9._:-]{0,127}$/;

function id(value, name) {
  if (typeof value !== "string" || !idPattern.test(value)) {
    throw new TypeError(name + " must be a safe 1-128-character identifier");
  }
  return value;
}
function utc(value, name) {
  if (typeof value !== "string" || !/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$/.test(value)) {
    throw new TypeError(name + " must be a millisecond-resolution UTC timestamp");
  }
  const time = new Date(value);
  if (Number.isNaN(time.valueOf()) || time.toISOString() !== value) {
    throw new TypeError(name + " must be a real calendar timestamp");
  }
  return value;
}
/** @param {unknown} candidate @param {{receivedAt?: string}} [options] @returns {AgentEvent} */
export function parseAgentEvent(candidate, options = {}) {
  if (candidate === null || typeof candidate !== "object" || Array.isArray(candidate) ||
      ![Object.prototype, null].includes(Object.getPrototypeOf(candidate))) {
    throw new TypeError("event must be a plain object");
  }
  const descriptors = Object.getOwnPropertyDescriptors(candidate);
  const keys = Reflect.ownKeys(candidate);
  if (keys.length > fields.size || keys.some((key) =>
      typeof key !== "string" || !fields.has(key) || !Object.hasOwn(descriptors[key], "value"))) {
    throw new TypeError("event contains unsupported properties or accessors");
  }
  if (candidate.version !== 1) throw new TypeError("unsupported schema version");
  if (!AGENTS.includes(candidate.agent)) throw new TypeError("unsupported agent");
  if (!sources.has(candidate.source)) throw new TypeError("unsupported source");
  if (!EVENT_TYPES.includes(candidate.type)) throw new TypeError("unsupported event type");
  const event = {
    version: 1,
    eventId: id(candidate.eventId, "eventId"),
    sessionId: id(candidate.sessionId, "sessionId"),
    agent: candidate.agent,
    source: candidate.source,
    type: candidate.type,
    occurredAt: utc(candidate.occurredAt, "occurredAt"),
    receivedAt: utc(options.receivedAt ?? new Date().toISOString(), "receivedAt"),
  };
  if (candidate.project !== undefined) {
    if (typeof candidate.project !== "string" || candidate.project.length < 1 ||
        candidate.project.length > 160 || /[\x00-\x1f\x7f]/.test(candidate.project)) {
      throw new TypeError("project must be a short display label");
    }
    event.project = candidate.project;
  }
  if (Buffer.byteLength(JSON.stringify(event), "utf8") > 8192) {
    throw new RangeError("event is too large");
  }
  return Object.freeze(event);
}
