# Academy hosting configuration

## 1. Introduction
A static host needs build instructions and response headers. The same pattern serves a product handbook or documentation site.

## 2. History and evolution
Static deployment evolved from copying files onto servers to automated source builds and CDN delivery. Browser security headers add resource-loading controls at delivery.

## 3. Prerequisites
Learn npm scripts, static asset directories, HTTP headers and Content Security Policy.

## 4. Mental model
Repository → locked install → build → dist → HTTP response with CSP.

## 5. Broader perspectives
An object store can publish the same files with a separate build pipeline. A server-rendered site would also need an application runtime.

## 6. AgentBell context
Academy is served independently of the Windows application. It publishes built chapters and UI assets.

## 7. Configuration walkthrough
The framework setting selects Vite. Install uses `npm ci --ignore-scripts` and build runs the package script. The host publishes dist. Every path receives a CSP permitting same-origin scripts, styles and connections, disabling objects and base URL overrides, and preventing framing.

## 8. Alternatives and trade-offs
Automatic install detection can reduce configuration. Explicit commands keep the intended lockfile and lifecycle behavior visible. An HTML meta CSP cannot enforce every response-header directive.

## 9. Production engineering
Check the live response headers after deployments and review the generated JSON as public content. A successful local build gives no evidence about the host's configuration.

## 10. Testing and debugging
Use `npm run build` and inspect dist locally. On a deployment, request the page and chapters.json, verify the CSP and use the browser console to identify blocked resources.

## 11. Independent exercises
Predict whether a script from a second origin loads. Build a tiny static site, apply a restrictive CSP, then diagnose a blocked inline script and move it to a same-origin file.

## 12. References
Suggested reading, links unchecked: [Vercel project configuration](https://vercel.com/docs/project-configuration) for deploy fields and [MDN CSP](https://developer.mozilla.org/en-US/docs/Web/HTTP/CSP) for browser policy.

## 13. Self-assessment
Explain how a commit becomes a deployed file. Identify which claims need inspection of the actual HTTP response.
