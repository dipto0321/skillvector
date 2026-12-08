# Work log

## About your build

| | |
|---|---|
| Stack you built in | Rust, Tokio, Axum, Askama, HTMX, SQLite, SQLx |
| Interface (API, CLI, UI, other) | Web UI |
| Coding agent(s) and model(s) | Codex CLI: GPT-6.2 Astra, GPT-6-Luna, and GPT-5.5; `codex-auto-review` run label (base model unverified) — primary implementation. OpenCode: `opencode/mimo-v2.6-flash-free` and other free-tier reviews whose exact IDs are unavailable — independent reviews. OpenCode: DeepSeek V4.1 Flash (`deepseek/deepseek-flash`) — Increment 5 finishing, Increment 6, final UX and verification. ChatGPT (GPT-6.2): human-confirmed architecture, design, guidance and QA. |
| Runtime LLM | Groq-hosted `openai/gpt-oss-120b`, separate from development agents. |
| Extensions built, if any | Editable quick preview, skill relationship map, safe workspace deletion, optional coach focus |

## Decisions

### D1. Serve HTML with Axum, Askama and HTMX

- **When/Area:** 7 December 2026 — Architecture and interface
- **Context:** We need a working browser demo on a short deadline while learning Rust.
- **Options considered:** Axum with Askama templates and HTMX fragment updates, or Leptos.
- **Choice:** Render the page and the gap preview on the server. Use HTMX to replace the preview after submission.
- **Why:** A single Rust server and HTML form keep the build simple and help us deliver quickly. Each preview requires a server round trip.
- **Agent's role:** The developer proposed the stack. Codex outlined the request flow and compared a separate React client. The developer explicitly selected this approach over Leptos.
- **Commits:** `927d1af`, `6b18a19` (visible HTMX errors), `32907a8` (accepted review merge), `1509443` (workspace).
- **Looking back:** Pending demo experience.

### D2. Author each goal's required skills

- **When/Area:** 7 December 2026 — Domain model
- **Context:** The official taxonomy identifies skills and parent categories. It supplies no goal definitions or prerequisite rules.
- **Options considered:** Author an ordered set of required skill IDs per goal, or infer mandatory prerequisites from parent links.
- **Choice:** For the initial FastAPI service goal, require Python (75) and FastAPI (430). Compute gaps against the supplied goal.
- **Why:** The result is explainable and repeatable. Each additional goal needs someone to select its requirements.
- **Agent's role:** Codex inspected the taxonomy, pointed out the JSON/JavaScript relationship and proposed a concrete FastAPI goal. The developer approved explicit requirements and asked that the example remain replaceable.
- **Commits:** `927d1af`, `6b18a19` (goal initialization contract), `32907a8` (review merge), `1509443` (learner-confirmed requirements).
- **Looking back:** D7 extends this choice by using taxonomy parents to suggest candidates while leaving confirmed requirements under learner control.

### D3. Use short-lived feature branches and scoped Conventional Commits

- **When/Area:** 7 December 2026 — Engineering tooling and Git history
- **Context:** Increment 1 landed directly on main. Before Increment 2, the developer wanted a stable main and an explicit review and merge point for each increment.
- **Options considered:** Continue committing directly on main, use short-lived branches from main, or introduce GitFlow with a permanent develop branch.
- **Choice:** Use focused branches, scoped Conventional Commits and explicitly approved non-fast-forward merges. Keep the official decision trailers.
- **Why:** Reviewers can inspect one increment before integration and follow its original commits afterward. Each integration costs a review step and a merge commit. A permanent develop branch adds coordination to a solo build.
- **Agent's role:** The developer specified and approved the workflow, commit format and approval gates. Codex checked the existing history and translated those instructions into repository policy and a private learning chapter.
- **Commits:** `4e43790` (policy), `8d3e850` (first approved merge).
- **Looking back:** The two-parent merge keeps the original Increment 1 and conventions commits reachable on main.

### D4. Maintain a private engineering handbook (retrospective)

- **When/Area:** Corrective entry recorded 7 December 2026 during the Increment 1 review follow-up. — Agent workflow and learning
- **Context:** The developer wanted to independently explain and reproduce the code. Original implementation `7d63f85` added the handbook instruction. The decision was omitted from the worklog at the time and that commit has no Decision trailer.
- **Options considered:** Session explanations alone, or a persistent private handbook maintained alongside each increment.
- **Choice:** Maintain the handbook outside the submission repository with source walkthroughs, practice and verified commit references.
- **Why:** The developer gets a durable learning record. Keeping it synchronized costs time each increment.
- **Agent's role:** The developer requested the handbook. Codex created it and the agent instruction. The developer relayed OpenCode's finding and requested this retrospective correction.
- **Commits:** Original implementation `7d63f85` (untagged). Corrective documentation `44d87cb` and review merge `32907a8` carry the D4 trailer.
- **Looking back:** Preserve the original history and link this correction prospectively.

### D5. Persist the local workspace in SQLite with SQLx

- **When/Area:** 7 December 2026 (numbered hackathon day unconfirmed for D5–D7). — Storage
- **Context:** Profiles and edits must survive restarts without a database service.
- **Options considered:** JSON snapshots, PostgreSQL, SQLite with migrations and a pool.
- **Choice:** SQLite/SQLx, one goal on each profile, foreign-keyed skill memberships. Positive supplied IDs and negative custom IDs share one catalog.
- **Why:** Constraints and atomic writes simplify local persistence. One editable goal avoids goal history and shared custom names suit a trusted local workspace.
- **Agent's role:** Developer approved SQLite/SQLx and migrations. Codex selected the schema and ID ranges.
- **Commits:** `ddcabbc`, `1509443`, `288a89c`, `c6d06d5` (review contracts), `21f5e0a` (merge).
- **Looking back:** Reassess one-goal scope when planning paths.

### D6. Compare confirmed skills at four ordered levels

- **When/Area:** 7 December 2026. — Domain
- **Context:** Knowing a skill by name alone cannot identify an underqualified learner.
- **Options considered:** Presence only, arbitrary numeric scores, four named ordered levels.
- **Choice:** Compare Beginner through Expert by stable skill ID; classify each confirmed requirement as missing, insufficient or satisfied, in catalog name and ID order.
- **Why:** Transparent comparisons and stable demo results; the scale is a product convention.
- **Agent's role:** Developer proposed the scale; Codex maps it to an ordered Rust enum and checked SQLite values.
- **Commits:** `1509443`, `288a89c`, `c6d06d5`, `21f5e0a` (merge).
- **Looking back:** Self-assessment is coarse but reproducible.

### D7. Discover candidates by traversing taxonomy ancestors

- **When/Area:** 7 December 2026. — Graph discovery; extends D2.
- **Context:** OpenCode found that the preview only checked parent references.
- **Options considered:** Infer compulsory prerequisites, include broad sibling suggestions, or offer ancestors with their source as evidence.
- **Choice:** Walk parent chains from selected or confirmed official skills, deduplicate candidates and let learners accept or dismiss them. Gap analysis reads confirmed requirements only.
- **Why:** A short explanation can be traced to the supplied graph. Root skills may have no suggestions.
- **Agent's role:** Developer approved graph-guided discovery; Codex selected bounded ancestor traversal over broader matching.
- **Commits:** `1509443`, `288a89c`, `c6d06d5`, `21f5e0a` (merge).
- **Looking back:** Revisit suggestion relevance after manual review.

### D8. Order confirmed milestones with authored prerequisites

- **When/Area:** 7 December 2026. — Learning path.
- **Context:** Taxonomy parents suggest related skills. Learners control the confirmed requirements.
- **Options considered:** Infer prerequisites from taxonomy parents or author explicit ordering rules.
- **Choice:** Topologically sort confirmed requirements with a stable name and ID tie-break. Validate rule endpoints and cycles. Start with Python before FastAPI when both are confirmed.
- **Why:** Each ordering constraint can be explained. Coverage depends on authored rules.
- **Agent's role:** Codex proposed the rule and planner. The developer approved data-driven rules and limited initial coverage.
- **Commits:** `15f732d`.
- **Looking back:** Tests cover inactive cycles, independent steps and multiple prerequisites.

### D9. Preserve study credit by profile, skill and level

- **When/Area:** 7 December 2026. — Progress and replanning.
- **Context:** Editing a requirement can retire a milestone or raise its target.
- **Options considered:** Persist path snapshots or recompute from current requirements and durable completion facts.
- **Choice:** Store completions separately from self-assessed proficiency. Count only current requirements. Recheck targets and dependencies under a SQLite write reservation before recording new study.
- **Why:** A completed level survives removal and can cover lower targets. Higher targets keep their own study requirement. Full historical path layouts are unavailable.
- **Agent's role:** Codex proposed stable keys and derived paths. The developer required idempotence, transactional validation and distinct proficiency tracking.
- **Commits:** `15f732d`.
- **Looking back:** Concurrent replay and reopening a temporary database preserved progress in the HTTP tests.

### D10. Generate bounded advice for the current milestone

- **When/Area:** 7 December 2026. — Provider integration and learner privacy.
- **Context:** The coach needs enough technical context to personalize practice while preserving learner control.
- **Options considered:** Send full profile prose or project a bounded set of technical terms, skill levels and progress.
- **Choice:** Use Reqwest with a typed Groq adapter, strict JSON Schema on the verified default model, local validation and deterministic guidance on failure. Extract technical vocabulary locally.
- **Why:** Learner names, identifiers and arbitrary private prose stay local. Unrecognized terms lose nuance. Model overrides may produce invalid JSON.
- **Agent's role:** Developer approved Groq, limits, advisory scope and fallback. Codex checked model documentation and designed the context projection and response checks.
- **Commits:** `d9e15b3`, `f84856f` (browser acceptance remediation), `fb2cd7e` (sanitized startup warning).
- **Looking back:** Browser QA saw live Python and FastAPI success and one unexplained HTTP fallback after restoring configuration. Codex added bounded diagnostics, separate study and proficiency fields, and a fallback for exercises naming blocked skills. The model and manual retry policy are unchanged.

### D11. Recheck coaching against the current workspace

- **When/Area:** 7 December 2026. — Consistency and interface.
- **Context:** Profiles, requirements and study credit can change across tabs while the provider is working.
- **Options considered:** Store generated guidance with a revision, or generate on explicit request and compare fresh read snapshots.
- **Choice:** Carry a local context stamp from the rendered form, check it before and after generation, and discard obsolete results. Keep advice transient.
- **Why:** No migration or provider wait inside a transaction. Each generation costs a second workspace read.
- **Agent's role:** Developer required freshness and read-only behavior. Codex selected optimistic checks and native form support.
- **Commits:** `d9e15b3`, `f84856f` (browser acceptance remediation).
- **Looking back:** Browser QA reported missing stale feedback and focus loss. HTMX now receives a dedicated fragment. Isolated Chrome with a synthetic provider verified Enter-key recovery for outdated tabs and edits during generation. Independent browser retest passed stale recovery and focus. Actual screen-reader announcements remain unverified.

### D12. Organize SkillVector around the learner’s next milestone

- **When/Area:** 8 December 2026. — Product design and server-rendered interface.
- **Context:** Profiles, planning, coaching and skill editing shared a long page with little hierarchy.
- **Options considered:** Client-side tabs, separate routes or linked sections in the existing workspace.
- **Choice:** Use native anchors, a responsive path and coach pair, and a comparison table. Derive overview counts from the same read as the planner. Share the branded shell, CSS and SVG across full pages.
- **Why:** Native navigation works without scripting and the existing HTMX swap boundaries stay meaningful. Keeping all sections available increases page length.
- **Agent's role:** Developer specified the brand, learning workflow and constraints. Codex designed the identity, templates, responsive progression and verification.
- **Commits:** `8a89edc` (shared brand, directory and preview), `f55df4f` (workspace and progress), `6d14fa7` (review remediation: contrast, coach actions, copy, terminology and metric label).
- **Looking back:** Headless Chromium checked seven views at 390, 768, 1024 and 1440px. Mobile inspection exposed split words in the gap table. Automatic column sizing fixed the sample. Keyboard stale recovery, native preview and local fallback passed. OpenCode's independent review found no P0/P1 product defects; it flagged the dirty worktree and P3 polish. Earlier ChatGPT Work browser acceptance approved with minor issues, but its serving Git revision was uncertain because unrelated changes were later present in the worktree. Those changes were isolated in a local stash. Commit `6d14fa7` addressed the approved polish. The human then reported 14/14 manual browser checks passing against confirmed HEAD `2c4bd69` with an isolated temporary database. That human acceptance is separate from OpenCode's engineering verification. Screen-reader speech and cross-browser behavior remain unverified.

### D13. Edit quick gap drafts in the browser
- **When/Area:** 8 December 2026; quick preview and validation.
- **Context/Options:** The sample accepted only fixed checkboxes and could not compare levels. Persist rows, add learner management, or keep a transient validated draft.
- **Choice:** Render known and required rows with catalog selects, validate IDs and levels, compare with the existing assessment, and return a fragment or full page for HTMX and native posts.
- **Why:** The sample stays transient and explainable while reusing planner comparisons. A larger page is the trade-off.
- **Agent/Commits:** OpenCode/DeepSeek V4.1 Flash completed the preserved preview; the developer approved scope; `9018882`, `b98c4b5` (row labels).
- **Looking back:** Tests cover valid and native drafts, duplicates, unknown skills, missing and bad levels, focus restoration, and old checkbox posts. Manual browser acceptance remains pending.

### D14. Delete learner workspaces safely
- **When/Area:** 8 December 2026; profile lifecycle and data integrity.
- **Context/Options:** Profiles accumulated with no removal path, and SQLite could reuse a deleted highest ID. Consider GET deletion, soft deletion, or confirmed POST deletion with ID retirement.
- **Choice:** Show a GET confirmation page and delete only on POST with explicit confirmation and a freshness stamp, checked and applied inside one `BEGIN IMMEDIATE` transaction. Cascade owned records through foreign keys; migration 0003 retires deleted IDs so old URLs cannot identify another learner.
- **Why:** GET stays safe, stale tabs and concurrent edits fail with 409, and shared skills survive. The floor table is an extra migration and cannot recover IDs deleted before it existed.
- **Agent/Commits:** OpenCode/DeepSeek V4.1 Flash completed the preserved route, migration and tests; the developer confirmed deletion as intended scope; `9d30531`, `328b890` (transactional freshness).
- **Looking back:** Tests cover GET safety, cancellation, wrong confirmation and stamp, edit-after-confirmation, missing profiles, cascade cleanup, other learners, shared skills, new IDs, and upgrade from a synthetic 0002 database. Orphaned custom skills remain because skills are shared.

### D15. Accept an optional coach focus
- **When/Area:** 8 December 2026; AI coaching input.
- **Context/Options:** Learners could only request general milestone guidance. Persist free text, use a fixed topic list, or accept a transient validated focus.
- **Choice:** Accept an optional trimmed single-line focus up to 400 characters, reject control characters, send it as an untrusted topic preference, and retain it only in the response draft.
- **Why:** It tailors practice without storing extra learner data. The provider and model are unchanged; local fallback cannot tailor the focus.
- **Agent/Commits:** OpenCode/DeepSeek V4.1 Flash retained and tested the preserved focus field; the developer confirmed it as intended scope; `9d30531`.
- **Looking back:** Tests cover forwarding, empty omission, read-only state, overlong text and embedded control characters. Live prompt quality is not re-verified.

### D16. Make workspaces primary and clarify Quick Preview
- **When/Area:** 8 December 2026; navigation and preview interaction.
- **Context/Options:** `/` opened a FastAPI-specific preview, and removal was a dropdown option applied only after recalculation. Keep the preview primary, add a second utility, or make the learner directory primary and move preview to `/preview`.
- **Choice/Why:** Redirect `/` to the learner directory, expose `/preview` in navigation, and replace hidden removal with explicit add/remove controls that update immediately. Native actions remain available and analysis stays an explicit step.
- **Agent/Commits:** OpenCode/DeepSeek V4.1 Flash implemented the route, controls and tests; `29d2df8`.
- **Looking back:** HTTP tests cover the redirect, add/remove, draft preservation, duplicates, stale feedback and native fallback. Browser checks confirmed immediate add/remove, duplicate reset, preserved target values, stale messaging and no 390px overflow.

### D17. Unify product surfaces and map skill relationships
- **When/Area:** 8 December 2026; design system, workspace hierarchy and graph presentation.
- **Context/Choice/Why:** The interface mixed admin-form styling, developer copy and no visual representation of requirement relationships. Apply one light design system across directory, workspace, path, coach and skills; render HTML/SVG nodes and edges from existing entries, plan steps and prerequisites, with a text alternative. No analysis or provider semantics changed.
- **Agent/Commits:** OpenCode/DeepSeek V4.1 Flash implemented the design system, microcopy, graph and focused tests; `20f2d3c`.
- **Looking back:** Final gates pass 44 Rust and seven JavaScript tests. Headless Chrome checked desktop, 1024px, 720px and 390px; no page-level horizontal overflow. Synthetic screenshots were captured and not committed. Screen-reader speech and cross-browser acceptance remain unverified.

### D18. Separate study completion from proficiency assessment
- **When/Area/Context/Choice/Why:** Completing study looked like completing proficiency, offered no assessment path, and the map clipped content. Track study credit and proficiency separately; show Study completed only for study credit, offer Assess proficiency through the existing skills endpoint, and size the map from its columns and rows. No new persistence.
- **Agent/Commits:** OpenCode/DeepSeek V4.1 Flash fixed the states, map and tests; `25680bf`.
- **Looking back:** Browser HTMX checks changed metrics from 1/2 to 1/1 after assessment, with path, graph, gap table and coach synchronized. Tests cover study-only completion, below-target assessment, sufficient assessment, proficiency-only completion and deferred assessment. Non-fast-forward merge into main: `894f422` (parents `21fc776` and `1fafeea`).

## Anything else

P1-1 implemented and verified on the Increment 2 branch. The HTTP workflow discovers Python from FastAPI, dismisses or confirms it, compares levels and removes the requirement. A graph test changes parent links and checks cycles, missing references and deduplication. A two-process restart check reopened the persisted goal. Human acceptance and OpenCode review passed. The taxonomy supplies categories, not prerequisite guarantees. Ancestor suggestions are explainable candidates and may omit useful skills outside that chain.

Increment 3 passed all 11 core browser scenarios, restart-persistence and accessibility checks, and independent OpenCode review with no P0–P2 findings. The deferred P3 was inaccurate D1/D8 attribution in d5efddf: its focus, labels and prerequisite-status edits do not implement those decisions. Historical trailers and the commit remain unchanged; references were corrected without rewriting history. Final response contract assertions were added in 35cd78b. Non-fast-forward merge into main: c4bc621 (parents f9c4335 and 35cd78b).

Increment 4: OpenCode approved with no P0/P1/P2 findings and reported 28 Rust and four JavaScript tests passing. ChatGPT Work approved with minor issues. Live Groq recovery, stale-tab and in-flight changes, keyboard focus, fallback and learner state protection passed. The original transient HTTP failure remains unexplained. The separate path panel may stay stale until reopening. Sampled advisory guidance included an invalid uvicorn command and omitted completed study context. Possible nested live-region announcements are deferred to UI polish. Final local gates passed formatting, compilation, strict Clippy, 29 Rust tests and four JavaScript tests.

Increment 5: OpenCode approved with minor issues after an independent review. Unexpected editable-preview, deletion, migration and domain changes were found in the working tree; they were preserved in a local stash without being applied, dropped or completed. Previously reported Chromium acceptance covered the five core capabilities at four widths and approved with minor issues, but it could not establish the serving Git revision. OpenCode found no P0/P1 product defects and fixed the approved P3 contrast, coach-action, copy, terminology and metric-label items in `6d14fa7`. Final local gates passed formatting, locked compilation, strict Clippy, 31 Rust tests and six JavaScript tests. The human reported 14/14 manual browser checks passing against confirmed HEAD `2c4bd69` using an isolated temporary database, including 390px layout and 200% zoom. Human browser acceptance is separate from OpenCode's engineering verification. Screen-reader speech and cross-browser behavior remain unverified. The deferred standalone router-asset coupling, workspace deletion, editable preview and migrations remain out of scope. Non-fast-forward merge into main: `9cda954` (parents `3bb2b48` and `29b4676`).

Increment 6: OpenCode/DeepSeek V4.1 Flash recovered the preserved stash by message and commit, applied it without popping, resolved conflicts toward Increment 5, and kept the stash intact. OpenCode's prior independent review remains the engineering baseline. Final local gates passed formatting, locked compilation, strict Clippy, 36 Rust tests and seven JavaScript tests; the human reported broad manual browser testing passing, though not every individual criterion was explicitly verified. Non-fast-forward merge into main: `a4d1403` (parents `afacdf1` and `98d89f9`).
