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

## Git workflow

Official hackathon rules and decision tracking take precedence over these conventions. Apply the conventions prospectively and preserve every existing commit, including Increment 1.

### Branches

- Keep `main` stable and verified. Start each increment or independently scoped feature on a dedicated local branch from up-to-date `main`. Keep branches short-lived and focused. Do not implement substantial features directly on `main`.
- Use lightweight feature branches. Do not introduce full GitFlow or a permanent `develop` branch.
- Use a descriptive lowercase kebab-case slug after one of these prefixes: `feat/` (functionality), `fix/` (bugs), `refactor/` (restructuring), `test/` (test improvements), `docs/` (documentation), `chore/` (maintenance/configuration), `perf/` (performance), `build/` (build configuration), or `ci/` (continuous integration). Examples: `feat/persistent-profiles`, `fix/gap-validation`, `refactor/domain-models`, `chore/git-conventions`.
- Inspect branch and working-tree status before switching. If there are uncommitted changes, determine their ownership and purpose first. Preserve them.

### Commits and decision links

- Use Conventional Commits: `<type>(<scope>): <description>`. Choose a meaningful project scope and a type from `feat`, `fix`, `refactor`, `test`, `docs`, `chore`, `style`, `perf`, `build`, `ci`, `revert`.
- Write a concise imperative subject, preferably under 72 characters, without a final period. Explain non-obvious reasoning or context in the body. Example: `fix(validation): reject unknown skill identifiers`.
- Make small, logically related commits. Avoid vague subjects such as “update” and keep unrelated changes separate.
- Record each approved significant decision before or alongside its first implementing commit. End **every** applicable implementation message with a separate `Decision: Dn` trailer for each actual decision. Never invent IDs or hashes.
- Record real short implementation hashes in subsequent worklog commits, e.g. `docs(worklog): record implementation commit references`. A documentation-only hash update needs a trailer only if it also implements a recorded decision. Keep the official worklog under 200 lines.

### Before committing implementation changes

1. Inspect the diff and review the exact staged files and contents for credentials, secrets, local databases and private data.
2. Run `cargo fmt --check`, `cargo check`, `cargo clippy` and `cargo test`. Verify relevant acceptance criteria. Report failures and skipped checks accurately.
3. Update the official worklog where applicable and synchronize the private handbook with the actual implementation. Inspect any newly staged changes before committing.

### Integration and authority

- The agent may create local branches, maintain approved decision records, commit approved work locally, update worklog and handbook hash references, and recommend merge readiness.
- Before merging, verify scope completion, passing checks, correct worklog entries and trailers, and an up-to-date handbook. Required human acceptance and independent review must be complete or explicitly waived by the developer.
- Report branch status and obtain explicit merge approval before integrating into `main`. Use a non-fast-forward merge to preserve the branch's commits, for example:

  ```sh
  git switch main
  git merge --no-ff feat/persistent-profiles -m "chore(merge): integrate persistent learner profiles"
  ```

- Require explicit approval before pushing, making significant unapproved architectural decisions, or performing potentially destructive Git operations. Rebase, amend, squash merges, force-push, destructive resets and any other history rewriting are prohibited.
- When introducing a Git operation, briefly explain what it does, why it is useful here, its effect on history and how to inspect the result.

## Learning objective

The developer is experienced with TypeScript and Python but new to Rust.

Teach only the Rust concepts relevant to the current implementation. Use TypeScript or Python comparisons when helpful.

The developer must be able to understand and explain every significant architectural decision.

Maintain the developer's private `../RUST_ENGINEERING_HANDBOOK.md` outside Git and separate from the official worklog. For each approved increment, teach the minimum concepts up front, then sync its learning module to the verified source and actual commit hashes. Include code walkthroughs, execution flow, trade-offs, observed debugging lessons, independent practice, assessment and official references. Request permission for external writes. Report learning progress without making exercises a prerequisite for development.
