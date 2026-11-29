# CSS, visual systems and accessible motion
## Foundations and history
CSS was standardized in the 1990s to separate presentation from document structure. Flexbox and Grid later enabled flexible layout without table hacks. Learn cascade, specificity, inheritance, box model, media queries, stacking contexts and typography.
## Walkthrough
Initial root defines system fonts, colors and custom properties; dark media query overrides them. Universal border-box simplifies sizing. Buttons and inputs inherit fonts; focus-visible adds outline. Workspace uses column flex; toolbar and footer align with flex; panes use two-column grid; search and agent labels use nested grids. Sessions use native buttons, selection attribute selectors and semantic attention color. At 650px panes stack. Later reference-inspired rules override canvas and tokens, add brand mark, three-column summary, rounded surfaces and responsive summary rows. Final rules give first metric a gradient, isolated clipped pseudo-element geometry, soft shadows and 160ms interaction transitions. Dark gradient, reduced-motion and forced-colors overrides protect preferences. Cascade order matters; no continuous animation.
## Broader perspectives and trade-offs
Compare plain CSS, CSS modules, utility frameworks and native XAML styles. Tokens centralize decisions; repeated overrides can accumulate technical debt. Gradients and shadows can improve hierarchy but may reduce contrast or increase paint work. Responsive layout is not equivalent to accessibility.
## Exercises and debugging
Rebuild the layout with grid and flex separately; consolidate overrides without changing appearance. Use browser computed styles, contrast tools and performance profiler. Test 200% scaling, narrow width, dark mode, reduced motion and forced colors. Explain specificity versus source order and why decorative pseudo-elements use pointer-events:none. Visual regression and Windows review remain pending.
## Suggested references (unchecked)
https://developer.mozilla.org/en-US/docs/Web/CSS (CSS); https://www.w3.org/TR/WCAG22/ (accessibility); https://www.w3.org/TR/css-grid-1/ (layout); Josef Müller-Brockmann, Grid Systems in Graphic Design (visual hierarchy).

## Pulse styling
The modal uses existing surface tokens, bounded height and scrollable results, a restrained backdrop and forced-colors border. No additional animation or remote assets are introduced.

## Glance
Compact summary styling reuses existing theme tokens and native window chrome.
