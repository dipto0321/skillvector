# SkillVector

A local Rust learner workspace built with Axum, Askama, HTMX, Tokio, SQLx and SQLite. Run `cargo run --locked` with stable Rust and open <http://127.0.0.1:3000/profiles>. The original FastAPI gap preview is at `/`.

On startup SQLx applies embedded migrations and synchronizes the official taxonomy in a transaction. The default database is `skillpath.db` in the working directory. Set `SKILLPATH_DB` to use another file in an existing directory. Database files and SQLite sidecars are ignored by Git. Use synthetic profiles on this trusted local machine.

1. Create a profile with a display name, years of experience, optional summary, goal title and goal type. Reopen it from the profiles list after a restart.
2. Search the catalog for FastAPI. Confirm it as a requirement. The discovery section suggests Python and explains the parent relationship. Accept it at Intermediate, or dismiss it. You can also explore a target before confirming anything.
3. Save Python to your skills at Beginner. The analysis shows insufficient proficiency. Change your level to Intermediate to satisfy it. Remove a requirement to drop it from analysis. A dismissed skill can still be confirmed directly from the catalog.
4. Create a custom skill as either a requirement or an existing skill. Its stable ID can be selected in both places. Custom names are shared across local profiles.

Suggestions follow only the official ancestor chain. They represent related categories, and only confirmed requirements affect the assessment. The taxonomy describes relationships, not guaranteed prerequisites. Ancestors are explainable suggestions and may omit relevant skills outside that chain. Requirements appear in name order. One profile holds one editable goal. HTMX uses a pinned CDN script; native form navigation also works.

The learning path orders confirmed milestones by explicit prerequisites, then catalog name and ID. The initial rule puts Python before FastAPI when both are confirmed because FastAPI applications use Python. Other skill pairs currently have no authored dependency. Completed study and self-assessed proficiency can each clear a milestone. Only updating your skill level can close a proficiency gap. A higher study target requires new credit. Removing a requirement keeps its study record for reuse.

Verify with `cargo fmt --check`, `cargo check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `node --test tests/*.test.mjs`. Storage and HTTP tests use temporary database files.

## AI Learning Coach

Open a learner workspace and choose **Generate AI guidance** at the next actionable milestone. The coach explains a study strategy, why it fits, what to learn, what to build and how to check the result. Generating guidance reads the workspace. Use the separate study-completion and proficiency controls to record changes.

### Local configuration

For a new checkout, copy `.env.example` to `.env` only if you have no local configuration yet (`cp -n .env.example .env`). Set `GROQ_API_KEY` locally. Keep the placeholder in the tracked example. Set `GROQ_MODEL` to select another chat model. An absent model setting defaults to `openai/gpt-oss-120b`. At startup dotenvy reads the working directory’s `.env` before Tokio starts. Explicit process variables take precedence, including an explicitly empty key. Restart after changing configuration. If the local configuration file cannot be loaded or parsed, startup emits a fixed warning and coaching uses local guidance.

Run `cargo run --locked` and open <http://127.0.0.1:3000/profiles>. For an isolated demo, first set `export SKILLPATH_DB="$(mktemp -d)/coach.sqlite"` in the same shell. To try the local fallback, stop the process and run `GROQ_API_KEY='' cargo run --locked` with that database. Reopen the workspace after restarting. To restore file-based credentials after that one-command override, stop the process and run the original command again. An empty key exported in your shell must first be unset.

### Provider behavior

The default model supports strict JSON Schema on Groq’s chat completions API. Other model IDs receive the same JSON instructions with the schema option omitted. Every result passes local checks for structure, completion, nonempty text and length. Each section allows up to four entries of up to 600 characters. HTML is displayed as text. [Groq structured outputs](https://console.groq.com/docs/structured-outputs)

Groq receives years of experience, goal type, technical vocabulary matched locally in the goal and summary, proficiency and target levels, and current progress. Each topic, requirement and known-skill list is capped at 12. The current milestone is included independently. Names, database IDs and raw profile prose stay local. Custom labels are represented as “custom skill,” which limits the specificity of remote guidance.

The local server allows one in-flight generation. Requests allow 18 seconds, 2,048 output tokens and a 32 KiB response. Retries require a button press. Missing configuration, authentication and network failures, provider limits and unusable output show labeled local guidance for the current milestone. A changed context discards the result. Empty and completed paths skip generation. Coaching results last for the current view. On adapter failures, the local server writes the error category, HTTP status if received, elapsed milliseconds and a recognized Groq request ID if present to stderr. Record these fields when investigating a failed manual attempt.

### Verify without Groq

Run the checks above from the repository root. Rust tests use injected providers, synthetic keys, ephemeral loopback HTTP servers and temporary SQLite files. They require permission to bind to loopback. JavaScript tests cover workspace feedback. Live quality and account access can be checked separately with an explicitly configured local run.

### Increment 4 acceptance

OpenCode approved the feature with no P0, P1 or P2 findings and reported 28 Rust and four JavaScript tests passing. ChatGPT Work approved the browser retest with minor issues. Live Groq recovery, stale-tab recovery, changes during generation, keyboard focus, fallback and learner state protection passed. The earlier transient Groq HTTP failure remains unexplained.

### Increment 5 acceptance

OpenCode's independent review approved the server-rendered interface with minor issues and no P0/P1 product defects. Previously reported Chromium checks covered the five core capabilities at four widths and approved with minor issues; the serving Git revision was not independently confirmed. Unrelated working-tree changes were isolated in a local stash. Commit `6d14fa7` applies the approved contrast, coach-action, copy and terminology fixes.

The human subsequently reported 14/14 manual browser checks passing against confirmed HEAD `2c4bd69` with an isolated temporary database, including 390px layout, 200% zoom, live AI guidance once, focus handling, fallback presentation and persistence. This human browser acceptance is separate from OpenCode's engineering verification. Formatting, locked compilation, strict Clippy, 31 Rust tests and six JavaScript tests pass. Actual screen-reader speech and cross-browser behavior remain unverified.

Generated guidance is advisory and may contain technical inaccuracies. One sampled response included an invalid `uvicorn` command and omitted completed study context. Reopen the workspace to refresh a separate learning-path panel that still shows an earlier milestone. Actual screen-reader announcements remain unverified. Review of possible duplicate announcements from nested live regions is deferred to UI polish.
