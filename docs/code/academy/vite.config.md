# Vite asset base

## 1. Introduction
Portable asset urls affects how a web application reaches its users. A public handbook may need the same behavior when its hosting path changes.

## 2. History and evolution
Modern frontend tools separate developer-time checks from the assets served to browsers. Configuration makes each build stage's assumptions explicit.

## 3. Prerequisites
Learn ES modules, npm scripts, HTML asset references and the difference between the browser and the build process.

## 4. Mental model
Source → build configuration → checked modules → deployable browser assets.

## 5. Broader perspectives
A server-rendered site may generate paths per request. A static SPA must choose URL and module conventions at build time.

## 6. AgentBell context
Academy builds sanitized chapter JSON and a typed UI. The published site runs independently from the desktop app.

## 7. Configuration walkthrough
defineConfig exports the Vite configuration and provides types for its options. The base setting is ./, so generated asset references are relative to the served document. React routes use fragments, which leave that document URL intact. The application builds the chapter index URL from BASE_URL.

## 8. Alternatives and trade-offs
A fixed deployment path can simplify production assumptions. Portable output is easier to preview in folders and requires testing relative paths.

## 9. Production engineering
Keep local and CI commands aligned. Build and inspect a production artifact before relying on development-server behavior.

## 10. Testing and debugging
Build with npm run build and inspect dist/index.html. Serve the output from a nested directory and check that the assets and chapters.json load.

## 11. Independent exercises
Change the base to an absolute path in a disposable project. Predict which URLs change and test at the root and a nested path. Explain how you would verify the same property in a different bundler.

## 12. References
Suggested reading, link unchecked. The [Vite base option](https://vite.dev/config/shared-options.html#base) explains the corresponding options for developers familiar with a basic frontend build.

## 13. Self-assessment
Explain which stage consumes this file, what behavior it controls and one failure a local build can catch.
