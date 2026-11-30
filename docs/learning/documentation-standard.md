# Learning documentation standard

Goal: develop independent engineering judgment and the ability to rewrite AgentBell from understanding, not memorization.

Every handwritten source and test file has a matching guide under docs/code. Shared conceptual chapters may be linked to avoid repetition, but each file guide must explain its own implementation. Existing brief guides are preliminary.

## Required guide structure
1. General introduction: define the topic in ordinary language, why it matters, real-world examples outside AgentBell.
2. History and evolution: important origins, milestones, motivations and trade-offs; distinguish historical facts from interpretation and cite reliable sources.
3. Prerequisites and learning order: concepts, vocabulary and small independent examples.
4. Mental models: diagrams or analogies where useful, execution and data flow, invariants and limitations of analogies.
5. Broader perspectives: compare languages, paradigms, operating systems and architectural approaches when relevant; avoid forced comparisons.
6. AgentBell context: problem, dependencies, interfaces, responsibilities and reasons for choices.
7. Code walkthrough: each function, type and significant branch; ownership, state, errors, complexity and edge cases.
8. Alternatives and trade-offs: what else could work, when to choose it, and why we did not.
9. Production engineering: security, performance, reliability, accessibility, observability and maintenance as applicable.
10. Testing and debugging: test purpose, failure modes, reproduction steps, tools and expected outcomes.
11. Independent exercises: predict behavior, implement from scratch, change constraints, debug a defect, and transfer the concept to another project. Keep solutions separate.
12. References and further reading: primary documentation, foundational papers or books, contrasting viewpoints and practical resources; annotate what each teaches, level and relevant chapter. Verify links and historical claims when researching; never fabricate citations. Mark suggested resources not yet checked.
13. Self-assessment: explain without code, design alternatives, implement independently and justify decisions.

## Shared curriculum map
- Programming foundations: memory, types, ownership, errors, concurrency, abstraction.
- Systems: processes, threads, OS boundaries, IPC, filesystems and networking.
- Data: relational theory, transactions, indexes, journals and persistence.
- Security: threat modeling, authentication, cryptography, least privilege and supply chains.
- Frontend: browser history, DOM, CSS, reactive rendering, state and accessibility.
- Architecture: modularity, coupling, cohesion, domain modeling, ports/adapters and trade-offs.
- Engineering practice: testing, debugging, version control, CI/CD, packaging and profiling.

Suggested starting references (not independently checked in this commit): The Rust Programming Language https://doc.rust-lang.org/book/ ; SQLite documentation https://sqlite.org/docs.html ; MDN https://developer.mozilla.org/ ; React https://react.dev/learn ; Microsoft Windows documentation https://learn.microsoft.com/windows/ ; Tauri https://v2.tauri.app/ ; Git https://git-scm.com/book/en/v2 . Add annotated, topic-specific sources as each chapter is researched.

## Completion policy
A short implementation note is not a finished learning chapter. Expand existing guides in dependency order and track gaps. New code should include its guide in the same commit. Prefer accuracy and depth over word count; link shared chapters instead of duplicating them. Keep code examples runnable or explicitly mark pseudocode. No claim of completed exercises or verified links without evidence.

## Professional education redesign (supersedes checklist-first presentation)
The 13 requirements are editorial coverage criteria, not mandatory visible headings. Separate concept courses from source reference. Begin with a professional problem and measurable outcomes, teach vocabulary before using it, build a worked example in small steps, ask learners to predict and explain, then provide a guided lab, independent transfer task, separate solution and mastery rubric. Use plain English without sacrificing technical precision. Never assume AI literacy or programming experience. Explicitly distinguish model, agent, tool, runtime, hook and application. Explain why before syntax. Use realistic failure scenarios, diagrams with explanatory captions, and runnable examples with expected output. Source guides link to prerequisite lessons and explain decisions/invariants rather than paraphrasing lines. Mark historical claims and external references verified only when checked. Do not count a chapter as complete merely because headings exist.
