<div align="center">
  <img src="assets/vector.svg" alt="SkillVector logo" width="96" height="96">
  <h1>SkillVector</h1>
  <p><strong>Give your skills direction.</strong></p>
  <p>An AI-powered adaptive learning platform that transforms skill gaps into personalized learning journeys.</p>

  <p>
    <img alt="Rust 2024" src="https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white">
    <img alt="Axum 0.8" src="https://img.shields.io/badge/Axum-0.8-5C2D91">
    <img alt="Askama 0.14" src="https://img.shields.io/badge/Askama-0.14-6A5ACD">
    <img alt="HTMX 2.0.4" src="https://img.shields.io/badge/HTMX-2.0.4-3366CC">
    <img alt="SQLite and SQLx 0.8" src="https://img.shields.io/badge/SQLite-SQLx%200.8-003B57?logo=sqlite&logoColor=white">
    <img alt="Groq" src="https://img.shields.io/badge/Groq-gpt--oss--120b-F55036">
  </p>

  <p>
    <a href="#overview">Overview</a> ·
    <a href="#core-capabilities">Capabilities</a> ·
    <a href="#product-showcase">Product showcase</a> ·
    <a href="#learning-lifecycle">Learning lifecycle</a> ·
    <a href="#architecture">Architecture</a> ·
    <a href="#getting-started">Getting started</a> ·
    <a href="#testing-and-engineering-quality">Testing</a> ·
    <a href="#ai-integration-and-resilience">AI resilience</a> ·
    <a href="#agentic-engineering">Engineering log</a>
  </p>

  <p>
    <img src="docs/screenshots/03-adaptive-workspace.png" alt="SkillVector learner workspace showing metrics, an adaptive learning path, AI Coach and skill relationship map" width="100%">
  </p>
</div>

## Overview

Skill goals fail for a familiar reason: the gap is visible, but the next action is not. A learner may know the role they want, the project they want to build or the stack they want to learn, yet still face a flat list of skills, generic courses and no clear connection between current proficiency and the next useful step.

SkillVector turns that gap into a working learning loop. A learner creates a profile, records existing skills and confirms the requirements for a goal. The application traverses the supplied skill taxonomy, compares proficiency against each requirement, orders an adaptive learning path and keeps study credit separate from self-assessed proficiency. The learner can then record progress, update their level and request optional AI coaching for the next actionable milestone.

The result is a local-first learner workspace: server-rendered, deterministic where correctness matters and explicit about where AI is advisory.

> **Scope:** SkillVector is a hackathon demonstration project. It runs as a single local process and is not a production deployment, a multi-tenant service or an authenticated product.

## Demo video

[Watch the official SkillVector demo on Loom](https://www.loom.com/share/9287a6f0291349738eb1106936ccfea9).

## Core capabilities

The five mandatory hackathon capabilities are:

| Hackathon capability | SkillVector implementation |
|---|---|
| Skill profile | Persistent learner workspaces with experience, goal, current skills, target skills and proficiency levels. |
| Gap analysis | Official taxonomy plus custom skills, related-skill discovery, proficiency comparison and a detailed gap table. |
| Learning path | Explicit prerequisites, adaptive ordering, blocked/ready states and replanning when requirements change. |
| Progress check | Retained study credit, contextual proficiency assessment, next-milestone guidance and clear separation from recorded proficiency. |
| Agent feature | Personalized AI Coach with optional focus, validation, stale-context protection, one in-flight request and local fallback. |

### Supporting product capabilities

These are product enhancements, not additional scored hackathon extensions:

- **Dynamic Skill Map:** A data-derived relationship view with proficiency and study states.
- **Explicit proficiency assessment:** Offered after study completion; never applied automatically.
- **Editable Quick Gap Preview:** Explicit add/remove controls, immediate draft editing and on-demand analysis.
- **Safe workspace deletion:** Confirmed POST, transactional freshness check and cascading cleanup.
- **Optional coach focus:** A bounded topic preference for one coaching request.
- **Graceful local guidance:** Deterministic fallback when AI is unavailable or invalid.

## Product showcase

### Quick Gap Preview

<img src="docs/screenshots/01-gap-preview.png" alt="Editable SkillVector quick gap preview with current skills, target requirements and skill gap analysis" width="100%">

Compare current and target levels before creating a workspace. Add and remove rows immediately, then analyze on demand.

### Learner directory

<img src="docs/screenshots/02-profile-directory.png" alt="SkillVector learner directory with a saved workspace and creation form" width="100%">

The learner directory is the primary entry point. Open an existing workspace, review its goal, or create a new one.

### Personalized AI Coach

<img src="docs/screenshots/04-ai-coach.png" alt="SkillVector AI Coach showing personalized strategy, learning objectives, practice and completion criteria" width="100%">

The coach turns the current milestone into a practical study strategy. Guidance is advisory; learners remain in control of proficiency and progress.

### Mobile experience

<img src="docs/screenshots/05-mobile-workspace.png" alt="SkillVector learner workspace at mobile width with metrics, learning path and proficiency assessment" width="390">

The workspace remains readable at mobile width with a stacked path, assessment controls and skill map.

## Learning lifecycle

1. Create a learner workspace.
2. Define a learning goal as a project, role or stack.
3. Record existing skills and proficiency.
4. Configure target skills and discover related skills through the taxonomy.
5. Explore proficiency gaps and skill relationships.
6. Follow the adaptive learning path.
7. Request personalized AI guidance for the next milestone when useful.
8. Complete study milestones.
9. Assess proficiency when ready.
10. Continue with the updated path as prerequisites, gaps and recommendations change.

```mermaid
flowchart LR
    A["Create workspace"] --> B["Define goal"]
    B --> C["Record current skills"]
    C --> D["Set targets and discover related skills"]
    D --> E["Review gaps and skill map"]
    E --> F["Follow adaptive path"]
    F --> G["Optional AI guidance"]
    G --> H["Complete study milestone"]
    H --> I["Assess proficiency"]
    I --> J{"Target met?"}
    J -->|Not yet| F
    J -->|Yes| K["Close gap and unlock next"]
    K --> F
```

### Recorded proficiency is not study completion

| Signal | Meaning | Effect on the workspace |
|---|---|---|
| Recorded proficiency | The learner’s self-assessed level in a skill. | Closes a proficiency gap when it meets the requirement. |
| Study completion | Practice credit for a specific skill and target level. | Can clear a learning-path milestone and unlock dependent steps. It does **not** create a proficiency record. |

This distinction is deliberate. Watching a lesson or completing an exercise is evidence of practice, not proof of ability. The gap table continues to show the recorded proficiency separately.

## Graph-based analysis

The Skill Map visualizes the existing deterministic analysis rather than introducing a second graph engine.

- **Nodes** come from the learner’s actual confirmed target skills, not a hardcoded example.
- **Solid arrows** are explicit learning prerequisites from the authored planner rules.
- **Dashed arrows** are taxonomy parent relationships. A broader taxonomy category is not automatically a prerequisite.
- **Proficiency and study are independent**: a node can show Not assessed, Below target or Target met alongside Complete, Ready, Blocked and Study completed.
- The map refreshes with the existing full workspace swap after requirements, study completion or proficiency assessment.
- The visual layout shows up to eight requirement nodes. Larger sets remain fully available in the detailed gap table and the accessible text alternative.
- Mobile uses a stacked, content-driven layout rather than a compressed canvas.

### Taxonomy relationships are not guaranteed prerequisites

`data/skills.json` supplies skill names and parent categories. The discovery panel uses parent relationships to suggest broader skills, but a taxonomy relationship does not automatically mean “required before.” Only authored rules in `src/planning.rs` impose ordering; the current initial rule places Python before FastAPI when both are confirmed. Suggestions are explainable candidates, not a guarantee that they are complete or mandatory.

## Architecture

SkillVector is a Rust modular monolith. One Axum process serves the HTML application, static branding assets and form-based HTTP workflows; deterministic domain logic and persistence stay behind the HTTP layer.

```mermaid
flowchart TB
    Browser["Browser<br/>HTML forms + HTMX"] -->|HTTP| Axum["Axum router"]
    Axum --> Templates["Askama templates"]
    Axum --> Preview["Quick preview"]
    Axum --> Workspace["Workspace handlers"]
    Preview --> Catalog["data/skills.json"]
    Workspace --> Catalog
    Workspace --> Domain["Deterministic analysis + planner"]
    Domain --> Workspace
    Workspace --> Repo["SQLx repository"]
    Migrations["Embedded migrations 0001 to 0003"] --> SQLite[("SQLite")]
    Repo --> SQLite
    Workspace --> Coach["Coach orchestration"]
    Coach --> Projection["Bounded context projection"]
    Projection --> Groq["Groq Chat Completions"]
    Groq -->|validated guidance| Coach
    Groq -->|failure or invalid output| Fallback["Local deterministic guidance"]
    Fallback --> Coach
    Templates --> Browser
```

| Layer | Location | Responsibility |
|---|---|---|
| HTTP and composition | `src/lib.rs`, `src/workspace.rs` | Routes, extractors, form handling, redirects and response composition. |
| Presentation | `templates/`, `assets/` | Askama pages and fragments, native CSS, SVG branding and progressive enhancement. |
| Domain | `src/analysis.rs`, `src/planning.rs` | Level assessment, graph discovery, prerequisite ordering and milestone state. |
| Persistence | `src/storage.rs`, `migrations/` | SQLx pool, schema migrations, profile ownership, study credit and transactional writes. |
| AI boundary | `src/coach.rs`, `src/coach/groq.rs` | Bounded context projection, provider trait, Groq adapter, response validation and local fallback. |

### Why these choices

- **Axum + Tokio:** Small, typed HTTP layer with predictable async behavior and a straightforward path from routes to server-rendered responses.
- **Askama:** Compile-time-checked templates with contextual HTML escaping. Pages and HTMX fragments share the same typed context.
- **HTMX:** Small progressive-enhancement layer for catalog filtering, workspace edits, preview analysis and coaching. Native forms remain usable when the CDN script is unavailable.
- **SQLite + SQLx:** A zero-service local database with embedded migrations, foreign-key enforcement and transaction support. Suitable for a trusted local demo; not a distributed database.
- **Groq adapter behind a provider trait:** Keeps remote AI behind one boundary, makes failure explicit and lets tests use synthetic providers.

### Trade-offs

- The interface is server-rendered and refreshes large workspace sections after edits; it does not use a client-side SPA.
- SQLite and the single process keep setup simple but do not provide multi-tenant isolation or horizontal scaling.
- The AI path allows one in-flight generation per server and no streaming; interactive latency is bounded rather than instant.
- HTMX is loaded from a pinned CDN. Native navigation is the fallback, but the richest interactions require the script.
- The taxonomy is intentionally sparse. Ancestor suggestions can omit relevant skills, and only one explicit prerequisite is currently authored.

## Technology stack

| Area | Used in this repository |
|---|---|
| Language | Rust 2024 edition |
| Async runtime | Tokio |
| HTTP | Axum 0.8 |
| Templates | Askama 0.14 |
| Data | SQLite, SQLx 0.8 (`sqlite`, `migrate`, `macros`) |
| Serialization | Serde, `serde_json` |
| HTTP client | `reqwest` with rustls |
| Configuration | `dotenvy` |
| Errors | `thiserror` |
| Frontend | Server-rendered HTML, HTMX 2.0.4, native CSS and inline SVG |
| AI provider | Groq Chat Completions, default `openai/gpt-oss-120b` |
| Testing | `cargo test`, Node’s built-in test runner, `tempfile`, Tower’s `oneshot` |

No frontend framework, CSS framework, container stack or external database is required.

## Getting started

### Prerequisites

- Stable Rust with edition 2024 support.
- Git.
- Node.js 20 or newer for the JavaScript tests.
- Optional: a Groq API key for live coaching. Local fallback works without one.

### Clone and run

```sh
git clone https://github.com/dipto0321/skillvector.git
cd skillvector
cargo run --locked
```

Open <http://127.0.0.1:3000/profiles>. The learner profile directory is the primary entry point; `/` redirects there. The editable quick preview is at <http://127.0.0.1:3000/preview>.

### Environment configuration

```sh
cp .env.example .env
```

Set `GROQ_API_KEY` in `.env` if you want live coaching. `GROQ_MODEL` is optional and defaults to `openai/gpt-oss-120b`. The tracked `.env.example` contains only placeholders. `.env` is ignored by Git; process environment variables take precedence over the file.

### Database and migrations

The default database is `skillpath.db` in the working directory. Override it with `SKILLPATH_DB`:

```sh
export SKILLPATH_DB="$(mktemp -d)/skillvector.sqlite"
cargo run --locked
```

SQLx applies embedded migrations automatically at startup, then synchronizes the official taxonomy in a transaction. The schema includes profile ownership, memberships, dismissals, study completions and a retired-profile-ID floor. Use synthetic profiles; this local demo has no authentication.

### Run without an API key

```sh
SKILLPATH_DB="$(mktemp -d)/skillvector.sqlite" GROQ_API_KEY='' cargo run --locked
```

The coach uses deterministic local guidance for the current milestone. It is clearly labeled as not AI-generated and does not close proficiency gaps or change the learning path.

## Testing and engineering quality

Run the complete local verification from the repository root:

```sh
cargo fmt --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
node --test tests/*.test.mjs
```

Latest verified baseline: **44 Rust tests** and **7 JavaScript tests** passing.

The Rust suite covers HTTP contracts, editable preview add/remove and native fallback, stale analysis feedback, study-completion assessment, graph node and edge derivation, profile isolation, deletion confirmation and stale stamps, cascading cleanup, migration upgrade from a synthetic legacy database, ID retirement, planning, study credit, provider failure categories and coach state transitions. Tests use temporary SQLite files, synthetic configuration, injected providers and loopback HTTP servers; no live AI or production data is required.

JavaScript tests cover accessible preview and workspace feedback, coach focus restoration and error clearing. They do not constitute a full browser acceptance suite. Actual screen-reader speech and cross-browser behavior remain unverified.

## AI integration and resilience

The optional coach uses Groq Chat Completions at `https://api.groq.com/openai/v1/chat/completions`. The default model is `openai/gpt-oss-120b`; the default path requests strict JSON Schema output. Other configured model IDs receive the same plain-text JSON instructions without the schema option.

A request contains a bounded projection of the workspace: years of experience, goal type, matched technical vocabulary, proficiency and target levels, current progress and the actionable milestone. Learner display names, database IDs and raw profile prose stay local; matched skill names and levels are sent. Custom labels are sent as “custom skill,” which limits remote specificity.

Resilience measures include:

- **Bounded requests:** 18-second timeout, 2,048 output tokens and a 32 KiB response cap.
- **Bounded context:** topic, requirement and known-skill lists are capped, and each guidance section has a small item limit and character bound.
- **Validation:** structure, completion, non-empty text and length are checked before display; HTML is treated as text.
- **One in-flight generation:** a server-side semaphore prevents concurrent coaching work.
- **Stale-context protection:** a workspace stamp is checked before generation and again before the result is accepted.
- **Optional focus:** at most 400 trimmed characters, with control characters rejected; it is advisory topic input, not persisted profile data.
- **Deterministic fallback:** missing configuration, authentication failures, rate limits, timeouts, network errors, oversized or truncated responses, and invalid guidance all produce labeled local guidance for the current milestone.

AI is advisory by design. It does not control learner proficiency, study credit, confirmed requirements, prerequisite rules or path state. Those remain deterministic application behavior.

### Limitations

- Generated guidance can be technically inaccurate or generic; it is not a substitute for a qualified instructor or production assessment.
- Live model quality, latency and account access depend on the configured Groq account and model.
- Local fallback is deliberately conservative and cannot tailor exercises to the requested focus.
- Coaching results last for the current view and are not stored.
- The application does not stream responses or provide offline AI generation.
- No production deployment, availability guarantee or security certification is claimed.

## Agentic engineering

SkillVector was built incrementally with AI coding agents, explicit human steering and independent engineering review. The decision record is in [`.worklog/README.md`](.worklog/README.md), and the repository’s agent conventions are in [`AGENTS.md`](AGENTS.md).

The worklog preserves 18 engineering decisions, alternatives, trade-offs, human corrections, commit references and verification history. Work moved through short-lived feature branches and non-fast-forward merges; commits were not squashed, rebased or force-pushed, so the incremental history remains inspectable.

Sanitized evidence is available in [`agent/MANIFEST.md`](agent/MANIFEST.md) and [`agent/sessions/`](agent/sessions/). Raw logs, embedded images or attachments, private paths, credentials and unrelated project data are not included.

Agent and model attribution follows native session metadata and the worklog:

- **Codex CLI — GPT-6.2 Astra, GPT-6-Luna and GPT-5.5:** primary implementation. The short `codex-auto-review` run is a review label; its underlying base model is unverified.
- **OpenCode — `opencode/mimo-v2.6-flash-free`:** independent engineering review. Exact identifiers for the other free-tier review models are unavailable.
- **OpenCode — DeepSeek V4.1 Flash (`deepseek/deepseek-flash`):** Increment 5 finishing, polishing and bug fixes; Increment 6 implementation; final UX and release verification.
- **ChatGPT (GPT-6.2):** human-confirmed architecture planning, engineering guidance, design review and browser-based QA.

The application runtime model is separate: Groq-hosted `openai/gpt-oss-120b` at request time. Separate OpenCode review sessions for Increments 2–4 were not retained, and ChatGPT/ChatGPT Work local transcripts are unavailable. The manifest records these gaps rather than inventing mappings.

## Proxify Hackathon: Go Beyond Your Stack

This repository is the SkillVector submission for the **Proxify Hackathon 2026: Go Beyond Your Stack**. The original challenge brief is in [`docs/CHALLENGE.md`](docs/CHALLENGE.md).

The assigned distance was **Far**, and the selected implementation stack was **Rust**. The author’s primary experience is in TypeScript and Python, so the project deliberately used an unfamiliar systems language rather than translating a familiar framework into Rust syntax.

| Hackathon capability | Implemented surface |
|---|---|
| Skill profile | Persistent profile, experience, goal and skill levels. |
| Gap analysis | Graph discovery and proficiency comparison against confirmed requirements. |
| Learning path | Ordered milestones with explicit prerequisites and next-step state. |
| Progress check | Study completion, retained credit, proficiency separation and replanning. |
| Agent feature | Bounded Groq coaching with validation, stale checks, focus input and deterministic fallback. |

The main engineering outcomes were a typed modular monolith, compile-checked server-rendered templates, a deterministic domain model, transaction-safe profile lifecycle, and an AI boundary that fails visibly rather than silently.

**Demo video:** pending final recording. No link is included until a published URL exists.

## Author

**Dipto Karmakar**

- Portfolio: <https://diptokarmakar.me>
- GitHub: <https://github.com/dipto0321>
- Repository: <https://github.com/dipto0321/skillvector>

## Project status and limitations

- Local demonstration project; not production-ready or deployed as a hosted service.
- No authentication, multi-tenancy, horizontal scaling or external database support.
- No license file is included; usage terms are not declared in this repository.
- Manual browser testing was broadly successful, but not every individual acceptance criterion was explicitly verified.
- Screen-reader speech, cross-browser behavior and live AI output quality have not been systematically verified.
