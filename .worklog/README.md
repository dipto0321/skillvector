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
- **Commits:** `927d1af`, `6b18a19` (visible HTMX errors), `32907a8` (accepted review merge).
- **Looking back:** Pending demo experience.

### D2. Author each goal's required skills

- **When:** 7 December 2026
- **Area:** Domain model
- **Context:** The official taxonomy identifies skills and parent categories. It supplies no goal definitions or prerequisite rules.
- **Options considered:** Author an ordered set of required skill IDs per goal, or infer mandatory prerequisites from parent links.
- **Choice:** For the initial FastAPI service goal, require Python (75) and FastAPI (430). Compute gaps against the supplied goal.
- **Why:** The result is explainable and repeatable. Each additional goal needs someone to select its requirements.
- **Agent's role:** Codex inspected the taxonomy, pointed out the JSON/JavaScript relationship and proposed a concrete FastAPI goal. The developer approved explicit requirements and asked that the example remain replaceable.
- **Commits:** `927d1af`, `6b18a19` (goal initialization contract), `32907a8` (review merge).
- **Looking back:** Pending experience with further goals.

### D3. Use short-lived feature branches and scoped Conventional Commits

- **When:** 7 December 2026
- **Area:** Engineering tooling and Git history
- **Context:** Increment 1 landed directly on main. Before Increment 2, the developer wanted a stable main and an explicit review and merge point for each increment.
- **Options considered:** Continue committing directly on main, use short-lived branches from main, or introduce GitFlow with a permanent develop branch.
- **Choice:** Use focused branches, scoped Conventional Commits and explicitly approved non-fast-forward merges. Keep the official decision trailers.
- **Why:** Reviewers can inspect one increment before integration and follow its original commits afterward. Each integration costs a review step and a merge commit. A permanent develop branch adds coordination to a solo build.
- **Agent's role:** The developer specified and approved the workflow, commit format and approval gates. Codex checked the existing history and translated those instructions into repository policy and a private learning chapter.
- **Commits:** `4e43790` (policy), `8d3e850` (first approved merge).
- **Looking back:** The two-parent merge keeps the original Increment 1 and conventions commits reachable on main.

### D4. Maintain a private engineering handbook (retrospective)

- **When:** Corrective entry recorded 7 December 2026 during the Increment 1 review follow-up.
- **Area:** Agent workflow and learning
- **Context:** The developer wanted to independently explain and reproduce the code. Original implementation `7d63f85` added the handbook instruction. The decision was omitted from the worklog at the time and that commit has no Decision trailer.
- **Options considered:** Session explanations alone, or a persistent private handbook maintained alongside each increment.
- **Choice:** Maintain the handbook outside the submission repository with source walkthroughs, practice and verified commit references.
- **Why:** The developer gets a durable learning record. Keeping it synchronized costs time each increment.
- **Agent's role:** The developer requested the handbook. Codex created it and the agent instruction. The developer relayed OpenCode's finding and requested this retrospective correction.
- **Commits:** Original implementation `7d63f85` (untagged). Corrective documentation `44d87cb` and review merge `32907a8` carry the D4 trailer.
- **Looking back:** Preserve the original history and link this correction prospectively.

## Anything else

Open P1-1 for Increment 2: traverse actual parent relationships in the official taxonomy to discover and explain suggestions. Let learners accept, add or remove goal requirements. Store confirmed requirements separately from graph relationships and keep gap calculations deterministic and independently testable. Parent links alone never mandate prerequisites. Implementation and verification are pending.
