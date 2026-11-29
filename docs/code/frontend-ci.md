# Frontend CI
Windows runner installs dependencies without lifecycle scripts and type-checks/builds Vite. This is a preliminary build check, not reproducible release CI. Commit a reviewed lockfile, switch to npm ci and pin action SHAs before release. No UI interaction tests yet.
