# TypeScript contracts and native command boundaries
## Foundations and history
JavaScript emerged in 1995; TypeScript was introduced in 2012 to add static analysis and types. Learn structural typing, interfaces, generics, promises, JSON and runtime validation.
## Walkthrough
Session and Snapshot describe expected Rust DTOs; sequence is a string to avoid precision loss. sessionKey serializes an array of agent, source and ID, avoiding delimiter ambiguity. labels maps internal statuses to user language. statusLabel uses Object.hasOwn to reject inherited properties and falls back to Unknown signal. loadSnapshot invokes dashboard_snapshot with a generic return type. The generic is a compile-time assertion, not a runtime validator.
## Alternatives and security
Generated schemas, Zod-like runtime validators and discriminated unions can strengthen contracts. Native IPC differs from HTTP transport but still needs authorization and validation. Never interpolate identifiers into executable code. Explicit mappings prevent accidental claims of task success.
## Exercises and debugging
Write a runtime validator and test missing fields, invalid types, unknown statuses, composite key collisions and very large sequence strings. Compare TypeScript interfaces with Rust structs and JSON Schema. Explain why a successful type check cannot prove incoming JSON is valid. Dedicated frontend tests remain pending.
## Suggested references (unchecked)
https://www.typescriptlang.org/docs/handbook/intro.html (types); https://json-schema.org/ (runtime contracts); https://v2.tauri.app/develop/calling-rust/ (native commands).
