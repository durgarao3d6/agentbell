# A fixed response server for vendor compatibility tests

## Purpose and prerequisites
An agent runtime can be tested without purchasing inference or sending a project to an external model. This helper returns one fixed assistant message over a loopback-only HTTP stream. It contains no inference, tool calls, executable response or network forwarding. Learn TCP streams, HTTP framing, atomics, worker threads and ownership before using it. A useful first exercise is serving a constant byte string to one local client.

## Context, evolution and mental model
Deterministic service doubles separate a client's protocol behavior from a remote service's availability. They complement tests against a live service; neither substitutes for the other. This is a general testing perspective, not a historical priority claim. The vendor CLI remains real here; only the response service is fixed. The production AgentBell transport remains Windows named pipes and gains no TCP fallback.

A single worker accepts connections on 127.0.0.1 with an OS-selected port. Each supported request is consumed within limits and answered with three SSE events. No content from the request determines the returned text or causes an action. Other test environments could use an in-process HTTP library; this deliberately small fixture supports only the request shape exercised by the pinned vendor.

## Walkthrough
`Model::start` binds loopback, switches accept to nonblocking and starts the worker. An atomic stop flag permits cleanup; an atomic request counter proves the vendor actually used this local service. WouldBlock sleeps briefly to avoid busy spinning. Other accept failures fail the worker. More than eight requests fails rather than allowing an unbounded retry loop.

`respond` sets three-second read/write socket timeouts. It reads CRLF headers with a cumulative 32 KiB cap, requires exactly POST /v1/responses over HTTP/1.1, rejects transfer encoding, requires one content length, and caps the request body at one MiB. It drains that body directly into a sink without decoding, logging or retaining prompts/tool definitions.

The response contains fixed response.created, response.output_item.done and response.completed events, with a static assistant message and zero fixture usage. Content-Length bounds the SSE body and Connection: close ends the response. These usage values are fixture protocol fields, not performance or billing measurements.

`finish` signals shutdown, joins the worker and propagates worker failure before returning the count. Drop also signals and joins for cleanup after assertions, but avoids a second panic if the test is already unwinding. The socket timeouts bound a connected peer during cleanup. The vendor process has a separate deadline in the parent fixture.

## Alternatives, production limits and debugging
A production server needs a complete HTTP parser, routing, authentication and robust concurrency. This helper intentionally rejects chunked transfer, other methods/routes and oversized input, and is reachable only on the local test machine. It is not reusable as an application service. A maintained HTTP mock library could simplify richer scenarios at the cost of more test dependencies.

The native parent test requires exactly three served requests for its untrusted, trusted and rolled-back runs. A model-service route change must fail visibly; do not accept every route to hide incompatibility. Cross-target clippy can check types but cannot establish Windows runtime behavior. Inspect fixed assertion categories rather than logging request bodies. No real API credential is necessary; the custom fixture provider requires no key or login.

## Exercises and self-assessment
Predict what happens with duplicate Content-Length, an incomplete body or a ninth request. Build an independent bounded local echo fixture. Diagnose a client that changes to chunked requests without weakening production security claims. Transfer deterministic response testing to a payment-client sandbox and explain why it cannot prove real settlement. Distinguish vendor lifecycle coverage, model intelligence, external-service acceptance and AgentBell persistence evidence.

## References
Reviewed 2026-12-01: [Codex 0.172.0 response test helpers](https://github.com/openai/codex/blob/rust-v0.172.0/codex-rs/core/tests/common/responses.rs), the SSE event shapes used by its own runtime tests. Suggested unchecked references: Rust TcpListener/TcpStream documentation for nonblocking accept and timeouts; MDN server-sent events for event-stream framing. This fixture is not a general HTTP specification implementation.

Unexpected route diagnostics contain only the first request line, capped at 160 characters; headers and request bodies remain excluded. The parent configures a custom Responses provider with WebSockets disabled and retries zero, matching this helper's deliberately narrow HTTP contract. It does not relax the route assertion to make an unknown transport pass.

Windows can inherit nonblocking mode from the listening socket. `respond` now explicitly selects blocking mode before applying its bounded read/write timeouts, so fragmented or delayed request headers wait for data instead of intermittently returning WouldBlock. The regression test connects without sending bytes, requires the responder to remain pending for a bounded interval, then sends the request and checks the fixed HTTP response. It tests the actual accepted socket path on Windows, where the original race occurred.
