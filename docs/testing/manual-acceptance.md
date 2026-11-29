# Windows manual acceptance plan

Not executed. Do not install hooks or load models until their respective security gates pass.

## Environment
Record Windows version, CPU, RAM, agent versions, IDE versions and WebView2 availability. Use a disposable repository and test credentials, never production secrets.

## Tests
- Build and run cargo test --workspace and cargo clippy --workspace --all-targets -- -D warnings.
- Once transport is implemented, verify same-user access, reject other users and remote clients, test pipe impersonation and replay, malformed frames, timeouts and restart.
- Once hook installation exists, preview changes, preserve existing hooks, verify rollback and collect redacted fixtures from each supported agent/client.
- Once UI exists, compare actual events with dashboard status; unsupported states must remain unknown. Verify quiet hours and notification deduplication.
- Once model security and sandbox gates pass, test tampered manifests, model bytes, restricted filesystem/network/process access, resource exhaustion, audio validation and fallback.
- Measure idle and active CPU/RAM, startup and speech latency on the actual machine. Record results, not targets.
- Once installer exists, test clean install, update, uninstall and preservation of user data.

## Release decision
Record pass/fail, version, evidence and remediation for every test. A missing test is not a pass. Voice remains disabled until all model security gates pass.
