# Academy TypeScript configuration

## 1. Introduction
Type checking in a bundled app affects how a web application reaches its users. A public handbook may need the same behavior when its hosting path changes.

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
The src include selects application sources. ES2022 targets a modern language baseline. ESNext and Bundler resolution model Vite imports. react-jsx uses the modern JSX transform. Strict checks source types and noEmit delegates build output to Vite. ES2022, DOM and DOM.Iterable describe platform APIs. skipLibCheck skips dependency declaration-file checking.

## 8. Alternatives and trade-offs
A fixed deployment path can simplify production assumptions. Portable output is easier to preview in folders and requires testing relative paths.

## 9. Production engineering
Keep local and CI commands aligned. Build and inspect a production artifact before relying on development-server behavior.

## 10. Testing and debugging
Run npm run build and identify the TypeScript phase. In a scratch copy, assign a number to a string state field and verify the compiler rejects it before Vite runs.

## 11. Independent exercises
Construct a TypeScript app that iterates DOM elements. Remove DOM.Iterable in a scratch config and diagnose the resulting type error. Explain how you would verify the same property in a different bundler.

## 12. References
Suggested reading, link unchecked. The [TypeScript configuration reference](https://www.typescriptlang.org/tsconfig/) explains the corresponding options for developers familiar with a basic frontend build.

## 13. Self-assessment
Explain which stage consumes this file, what behavior it controls and one failure a local build can catch.
