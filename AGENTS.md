# AGENTS.md

## Project context

This project is a submission for the Proxify 2026 "Go beyond your stack" hackathon.

Assigned distance: Far.
Selected stack: Rust.

## Sources of truth

- Official challenge README
- Official skills.json taxonomy
- Official .worklog/README.md template
- Approved project decisions

Do not invent challenge requirements.

## Technology stack

- Rust
- Axum
- Askama
- HTMX
- Tailwind CSS
- Tokio
- SQLite and SQLx
- Serde
- Reqwest
- Tracing
- thiserror

## Core capabilities

1. Skill profile management
2. Skill gap analysis
3. Personalized learning paths
4. Progress tracking and path adaptation
5. Meaningful LLM-powered functionality with graceful failure handling

## Engineering principles

- Prefer simple, idiomatic Rust.
- Use a modular monolith.
- Keep domain logic independent of HTTP handlers.
- Prefer deterministic logic for core functionality.
- Treat LLM responses as untrusted input.
- Validate all external input.
- Handle errors explicitly using Result.
- Avoid unwrap and expect in production request paths.
- Avoid unnecessary cloning and abstraction.
- Preserve completed learning steps when replanning.
- Never commit credentials, tokens, or private data.

## Agent workflow

Before implementation:

- Read the relevant requirements.
- Explain the proposed approach.
- Identify alternatives and trade-offs.
- Explain unfamiliar Rust concepts briefly.
- Wait for approval before significant architectural changes.

During implementation:

- Make small, focused changes.
- Do not introduce unrelated dependencies.
- Write tests for important domain behavior.
- Explain non-obvious ownership and borrowing decisions.
- Do not silently modify approved requirements.

After implementation:

- Run formatting, compilation checks, linting, and relevant tests.
- Report changed files and test results.
- Explain known limitations.
- Suggest a commit message.
- The agent is authorized to create local Git commits for approved implementation work after successful verification.
- The agent must maintain the official decision worklog and record actual commit hashes.
- Significant architectural decisions require human approval.
- Routine implementation decisions may be handled autonomously.
- Never push to a remote without explicit human approval.
- Never rewrite Git history.
- Explain significant decisions and commits so the developer can learn from the process.

## Decision tracking

- Follow the official worklog template.
- Record decisions when they are made.
- Use sequential decision IDs.
- Include relevant Decision trailers in commits.
- Never squash, rebase, or force-push the submission history.

## Learning objective

The developer is experienced with TypeScript and Python but new to Rust.

Teach only the Rust concepts relevant to the current implementation. Use TypeScript or Python comparisons when helpful.

The developer must be able to understand and explain every significant architectural decision.

Maintain the developer's private `../RUST_ENGINEERING_HANDBOOK.md` outside Git and separate from the official worklog. For each approved increment, teach the minimum concepts up front, then sync its learning module to the verified source and actual commit hashes. Include code walkthroughs, execution flow, trade-offs, observed debugging lessons, independent practice, assessment and official references. Request permission for external writes. Report learning progress without making exercises a prerequisite for development.
