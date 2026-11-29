# Academy navigation and state

## 1. Introduction
This file implements client-side navigation. The same techniques apply to a handbook with bookmarks.

## 2. History and evolution
Early web pages primarily navigated among separate documents. The browser platform subsequently added richer presentation and state APIs. Documentation can now support in-place exploration while retaining native document semantics.

## 3. Prerequisites
Start with HTML headings and links. Learn browser history, event handling and stylesheets, then inspect the rendered accessibility tree.

## 4. Mental model
A hash describes the current chapter or category. React renders it from the chapter index. Local storage holds study and theme preferences.

## 5. Broader perspectives
A multipage site delegates route changes to the browser. A client-rendered site can reuse its interface across route changes and needs explicit focus management.

## 6. AgentBell context
The group definitions drive category labels and filtering. The chapter type describes the build artifact. The module mounts App into the HTML root.

## 7. Code walkthrough
`read` and `save` handle storage errors. `matches` checks a chapter against a category. `hash` decodes the fragment and falls back on malformed encodings. App fetches chapters, registers and removes the hash listener, and derives the current chapter, category, visible results and progress. The theme effect updates the root and persists the selection. The navigation effect focuses the main landmark after a chapter or category change while keeping focus in search when it sends the reader to the overview. The skip button can focus the same landmark without changing the route. `href` encodes IDs and `toggle` stores the new study set. The rendered article consumes build-sanitized HTML. Previous and Next use the chapter order.

## 8. Alternatives and trade-offs
A framework router or design system can offer built-in conventions. This application uses browser and React primitives to keep the published site portable.

## 9. Production engineering
Keep navigation operable with the keyboard. Preserve deep links and use build output as the trust boundary for document HTML. Check small viewports and system preferences independently.

## 10. Testing and debugging
Search for a term, open a result with Enter, follow an Academy link, reload and go back. Confirm main focus after navigation, uninterrupted typing from an open chapter, and persistence after marking a chapter studied.

## 11. Independent exercises
Build a small index and router, then debug a route that fails to round-trip a space. Adapt it to a multi-section handbook.

## 12. References
Suggested reading, link unchecked: [React effects and lifecycle](https://react.dev/reference/react/useEffect) for intermediate web developers.

## 13. Self-assessment
Explain how this file affects reading a chapter. Describe a browser-level check that catches a failure invisible to the compiler.
