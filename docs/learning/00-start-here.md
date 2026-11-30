# Start here: From professional to AI systems engineer

You do not need to know artificial intelligence to begin. You do need curiosity, patience with unfamiliar terminology and a willingness to test your assumptions. This course uses AgentBell, a local companion for coding agents, as a running engineering case study.

## Your first problem

Imagine supervising three colleagues who work independently. One is waiting for your decision, one is still working, and one has stopped. You cannot continuously watch all three screens. What information would let you decide where to spend your attention?

A useful answer is a small set of observations: who is working, what changed, whether a decision is requested, and when the observation was received. You do not need their entire conversation. This distinction between useful signals and private content drives our design.

AgentBell is intended to collect such signals from coding agents. It is not itself a language model, and it must not approve actions on your behalf. Its live integration is still under development.

## What you will learn

By the end of the curriculum you should be able to explain how an AI coding agent works, trace information across an operating-system boundary, design a small typed application, persist events reliably, reason about security, build an accessible interface and verify the result. You will also learn to review AI-generated code instead of accepting it because it looks plausible.

## Learning sequence

1. AI literacy: models, inference, tokens, context, tools, agents, limitations and human oversight.
2. Computing foundations: programs, memory, processes, files, operating systems and networks.
3. Programming: values, types, functions, errors, Rust ownership and testing.
4. Data and architecture: events, state machines, SQL, transactions, modularity and interfaces.
5. Systems and security: IPC, asynchronous I/O, authentication, authorization and threat modeling.
6. Product engineering: React, Tauri, accessibility, notifications and local-first design.
7. Professional practice: Git, CI, debugging, profiling, supply chains and release engineering.
8. Capstone: design a small independent attention monitor and defend your decisions.

This is the intended curriculum, not a claim that all courses have already been authored.

## How to study

Read a concept lesson before its linked source guide. Work through the example without copying. Predict the result before running it. When your prediction is wrong, explain the discrepancy. Then attempt the independent exercise before reading its solution. Keep a notebook of decisions, evidence and unresolved questions.

## Diagnostic exercise

Without looking at source code, describe what should happen if a coding agent stops twice, the companion application is closed, or an unauthorized process sends a fake event. There is no expectation that you know the implementation yet. Your answers reveal which concepts you need to learn.

A strong eventual answer distinguishes observation from truth, duplicate delivery from a new event, durable storage from live monitoring, and authentication from authorization.

Next: [AI literacy: models and agents](01-ai-literacy.md).
