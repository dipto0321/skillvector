# Skillpath

A local Rust learner workspace built with Axum, Askama, HTMX, Tokio, SQLx and SQLite. Run `cargo run --locked` with stable Rust and open <http://127.0.0.1:3000/profiles>. The original FastAPI gap preview is at `/`.

On startup SQLx applies embedded migrations and synchronizes the official taxonomy in a transaction. The default database is `skillpath.db` in the working directory. Set `SKILLPATH_DB` to use another file in an existing directory. Database files and SQLite sidecars are ignored by Git. Use synthetic profiles on this trusted local machine.

1. Create a profile with a display name, years of experience, optional summary, goal title and goal type. Reopen it from the profiles list after a restart.
2. Search the catalog for FastAPI. Confirm it as a requirement. The discovery section suggests Python and explains the parent relationship. Accept it at Intermediate, or dismiss it. You can also explore a target before confirming anything.
3. Save Python to your skills at Beginner. The analysis shows insufficient proficiency. Change your level to Intermediate to satisfy it. Remove a requirement to drop it from analysis. A dismissed skill can still be confirmed directly from the catalog.
4. Create a custom skill as either a requirement or an existing skill. Its stable ID can be selected in both places. Custom names are shared across local profiles.

Suggestions follow only the official ancestor chain. They represent related categories, and only confirmed requirements affect the assessment. The taxonomy describes relationships, not guaranteed prerequisites. Ancestors are explainable suggestions and may omit relevant skills outside that chain. Requirements appear in name order. One profile holds one editable goal. Coaching is future work. HTMX uses a pinned CDN script; native form navigation also works.

The learning path orders confirmed milestones by explicit prerequisites, then catalog name and ID. The initial rule puts Python before FastAPI when both are confirmed because FastAPI applications use Python. Other skill pairs currently have no authored dependency. Completed study and self-assessed proficiency can each clear a milestone. Only updating your skill level can close a proficiency gap. A higher study target requires new credit. Removing a requirement keeps its study record for reuse.

Verify with `cargo fmt --check`, `cargo check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `node --test tests/*.test.mjs`. Storage and HTTP tests use temporary database files.
