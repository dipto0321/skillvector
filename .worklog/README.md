# Work log

## About your build

| | |
|---|---|
| Stack you built in | Rust, Tokio, Axum, Askama, HTMX |
| Interface (API, CLI, UI, other) | Web UI |
| Coding agent(s) and model(s) | Codex (GPT-6 for Increment 1 implementation) |
| LLM used in the agent feature | None yet |
| Extensions built, if any | None |

## Decisions

### D1. Serve HTML with Axum, Askama and HTMX

- **When:** 7 December 2026
- **Area:** Architecture and interface
- **Context:** We need a working browser demo on a short deadline while learning Rust.
- **Options considered:** Axum with Askama templates and HTMX fragment updates, or Leptos.
- **Choice:** Render the page and the gap preview on the server. Use HTMX to replace the preview after submission.
- **Why:** A single Rust server and HTML form keep the build simple and help us deliver quickly. Each preview requires a server round trip.
- **Agent's role:** The developer proposed the stack. Codex outlined the request flow and compared a separate React client. The developer explicitly selected this approach over Leptos.
- **Commits:** `927d1af`
- **Looking back:** Pending demo experience.

### D2. Author each goal's required skills

- **When:** 7 December 2026
- **Area:** Domain model
- **Context:** The official taxonomy identifies skills and parent categories. It supplies no goal definitions or prerequisite rules.
- **Options considered:** Author an ordered set of required skill IDs per goal, or infer mandatory prerequisites from parent links.
- **Choice:** For the initial FastAPI service goal, require Python (75) and FastAPI (430). Compute gaps against the supplied goal.
- **Why:** The result is explainable and repeatable. Each additional goal needs someone to select its requirements.
- **Agent's role:** Codex inspected the taxonomy, pointed out the JSON/JavaScript relationship and proposed a concrete FastAPI goal. The developer approved explicit requirements and asked that the example remain replaceable.
- **Commits:** `927d1af`
- **Looking back:** Pending experience with further goals.

### D3. Use short-lived feature branches and scoped Conventional Commits

- **When:** 7 December 2026
- **Area:** Engineering tooling and Git history
- **Context:** Increment 1 landed directly on main. Before Increment 2, the developer wanted a stable main and an explicit review and merge point for each increment.
- **Options considered:** Continue committing directly on main, use short-lived branches from main, or introduce GitFlow with a permanent develop branch.
- **Choice:** Use focused branches, scoped Conventional Commits and explicitly approved non-fast-forward merges. Keep the official decision trailers.
- **Why:** Reviewers can inspect one increment before integration and follow its original commits afterward. Each integration costs a review step and a merge commit. A permanent develop branch adds coordination to a solo build.
- **Agent's role:** The developer specified and approved the workflow, commit format and approval gates. Codex checked the existing history and translated those instructions into repository policy and a private learning chapter.
- **Commits:** Pending implementing commit.
- **Looking back:** Revisit after the first approved merge.
