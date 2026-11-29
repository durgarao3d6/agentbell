# Academy package manifest

## 1. Introduction
A package manifest describes tools and libraries that a project needs. A static documentation site can share it with contributors and builders.

## 2. History and evolution
Package managers moved dependency setup from machine-specific instructions into manifests. Lockfiles added reproducible transitive resolution.

## 3. Prerequisites
Learn JSON, semantic versioning, direct and transitive dependencies, and npm scripts.

## 4. Mental model
The manifest declares inputs and commands. The lockfile resolves versions and records integrity values. `npm ci` installs that graph.

## 5. Broader perspectives
Cargo separates crate manifests from a resolved lockfile too. A vendored build also stores the dependency sources.

## 6. AgentBell context
Academy uses React for the interface, Marked to parse chapters and sanitize-html to constrain the resulting HTML. TypeScript and Vite support compilation and bundling.

## 7. Configuration walkthrough
The package is private and runs as ECMAScript modules. Build generates chapters, type-checks the UI and writes the production bundle. Dev generates chapters before starting Vite. Preview serves the existing bundle. Dependencies and development tools specify exact direct versions. The lockfile also covers their dependencies.

## 8. Alternatives and trade-offs
Compatible version ranges allow upgrades when resolving a new lockfile. Exact versions make updates to direct packages explicit in review.

## 9. Production engineering
Review manifests together with lockfile diffs. Audits help identify known advisories, including build-time dependencies that process publishable HTML.

## 10. Testing and debugging
Run `npm ci --ignore-scripts`, `npm audit` and `npm run build`. If the install rejects a mismatch, compare the manifest to the lockfile before regenerating it.

## 11. Independent exercises
Change one version in a disposable package, predict the next locked install, then update the lock and explain the transitive diff. Repeat with a package used only at build time.

## 12. References
Suggested reading, links unchecked: [npm package.json reference](https://docs.npmjs.com/cli/v11/configuring-npm/package-json) for manifest fields and the [Vite guide](https://vite.dev/guide/) for the build and preview commands.

## 13. Self-assessment
Explain who consumes each script, why the lockfile is tracked, and what a clean audit establishes.
