# Academy layout and accessible motion

## 1. Introduction
This file implements responsive presentation. The same techniques apply to a mobile reference manual.

## 2. History and evolution
Early web pages primarily navigated among separate documents. The browser platform subsequently added richer presentation and state APIs. Documentation can now support in-place exploration while retaining native document semantics.

## 3. Prerequisites
Start with HTML headings and links. Learn browser history, event handling and stylesheets, then inspect the rendered accessibility tree.

## 4. Mental model
Theme variables set the palette. Media queries adapt columns to width and respond to motion preferences. Keyboard focus reveals the skip control.

## 5. Broader perspectives
A multipage site delegates route changes to the browser. A client-rendered site can reuse its interface across route changes and needs explicit focus management.

## 6. AgentBell context
The visual rules support Academy overview, search, navigation and chapter reading.

## 7. Code walkthrough
Base rules set box sizing and system fonts. Theme selectors and the OS media query supply light and dark palettes. Header, layout, sidebar and card grids position the main regions. Decorative shapes and hover transforms add motion to cards. The article wraps long words and scrolls overflowing code and tables. Focus-visible outlines identify keyboard targets. The mobile rules relax sticky navigation and wrap chapter actions. The skip control becomes visible on focus. Reduced-motion rules remove transitions and moving hover transforms.

## 8. Alternatives and trade-offs
A framework router or design system can offer built-in conventions. This application uses browser and React primitives to keep the published site portable.

## 9. Production engineering
Keep navigation operable with the keyboard. Preserve deep links and use build output as the trust boundary for document HTML. Check small viewports and system preferences independently.

## 10. Testing and debugging
At a narrow viewport, check the chapter action row and long code samples. Press Tab from the start of the page and observe the skip button. Enable reduced motion and verify cards do not move on hover.

## 11. Independent exercises
Design a grid that fits readable cards at narrow widths. Debug an overflow introduced by a long unbroken path and transfer the approach to a settings page.

## 12. References
Suggested reading, link unchecked: [MDN reduced-motion media query](https://developer.mozilla.org/en-US/docs/Web/CSS/@media/prefers-reduced-motion) for intermediate web developers.

## 13. Self-assessment
Explain how this file affects reading a chapter. Describe a browser-level check that catches a failure invisible to the compiler.
