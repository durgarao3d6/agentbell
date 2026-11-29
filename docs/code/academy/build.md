# Academy build and search index

## 1. Introduction
A static build can convert source documents into pages and a search index. Help centers use this pattern to ship a searchable manual without a database.

## 2. History and evolution
Markdown began as a readable text format with HTML output. Static site generators extend that conversion by rendering a whole collection before deployment.

## 3. Prerequisites
Learn file URLs, promises, Markdown, HTML entities and JSON. Compare the source `a & b` with the HTML `a &amp; b` and the browser's displayed text.

## 4. Mental model
Approved Markdown → parsed HTML → sanitized HTML → rendered article and visible text. Titles and search share the same sanitized input as the article.

## 5. Broader perspectives
A browser can construct a DOM and read its text. A Node build can use the existing HTML sanitizer to remove tags. A dedicated indexing service could add ranking at the cost of infrastructure.

## 6. AgentBell context
The public site fetches chapters.json. Every property is public, including fields that the UI only uses for matching.

## 7. Code walkthrough
The root and output URLs resolve relative to the script. `walk` reads directory entries, recurses into directories, and flattens the results. The script walks code and learning and builds a map from canonical repository URLs to sorted chapter IDs with slash separators. For each chapter, Marked parses source and sanitize-html applies the tag, attribute and URL allowlists. Its anchor transform resolves relative URLs against the repository document, emits hash routes for published chapters, and retains GitHub URLs for other relative targets and explicit fragments. Absolute URLs remain subject to the scheme allowlist. Invalid relative URLs lose their href. `visibleText` adds spaces at block boundaries, strips tags with the sanitizer, decodes escaped angle brackets and ampersands once, and normalizes whitespace. The first sanitized H1 supplies the title, with the chapter ID as fallback. The output directory is created recursively and receives the JSON. A read, parse, or write failure stops the build.

## 8. Alternatives and trade-offs
Raw source retains Markdown punctuation and hidden metadata. Tokenizing Markdown alone would need to replicate sanitizer decisions. The visible-text index supports substring search. Ranked search would require tokenization and scoring.

## 9. Production engineering
Review both rendered HTML and JSON before publishing. Keep the allowlist narrow. A fenced code sample remains searchable because the viewer can read it. Public build inputs and chapter IDs should contain public material.

## 10. Testing and debugging
Build with `npm run build` from academy. In a disposable checkout, add a chapter under docs/learning with a visible heading, HTML comment, script element and escaped code sample. In dist/chapters.json, verify the visible text matches, the escaped sample remains searchable, and hidden markers are absent from every field. Inspect a published relative link for an encoded chapter hash and an unpublished relative link for its GitHub destination.

## 11. Independent exercises
Predict the index for two adjacent paragraphs containing inline code. Build a small JSON index for a personal manual. Change its input from Markdown to sanitized HTML and troubleshoot words concatenating across paragraphs. Apply the same method to a glossary.

## 12. References
Suggested reading, links unchecked: [Marked documentation](https://marked.js.org/) for introductory Markdown rendering and [sanitize-html documentation](https://github.com/apostrophecms/sanitize-html) for intermediate allowlist and text-stripping behavior.

## 13. Self-assessment
Explain why hiding a field in the UI still exposes it. Reimplement the conversion from sanitized HTML to text and justify when you insert whitespace.
