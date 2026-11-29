# AgentBell learning library

**Purpose: Learn every concept well enough to rewrite this product yourself.** Documentation must be developed in the same PR as each code change.

Start with [learning path](learning-path.md), then [architecture](architecture.md) and [threat model](security/threat-model.md). Each source/test/workflow file has a mirrored guide under `docs/code/`.

| Code | Learning guide |
|---|---|
| `src/domain/events.js` | [Event boundary](code/src/domain/events.md) |
| `src/domain/sessions.js` | [State reducer](code/src/domain/sessions.md) |
| `src/domain/attention.js` | [Attention queue](code/src/domain/attention.md) |
| `src/demo.js` | [Synthetic demo](code/src/demo.md) |
| `test/events.test.js` | [Event tests](code/test/events.test.md) |
| `test/sessions.test.js` | [Session tests](code/test/sessions.test.md) |
| `test/attention.test.js` | [Attention tests](code/test/attention.test.md) |
| `package.json` | [Scripts](code/package.md) |
| `.github/workflows/ci.yml` | [CI](code/ci.md) |

Root policy/configuration files are explained in [project files](project-files.md).

**Daily practice:** Read the companion guide, close the code, reproduce its behaviour in a scratch file, run the tests, and explain the differences in your own words.
