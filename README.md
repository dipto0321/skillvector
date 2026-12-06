# Skillpath

A Rust learning-path prototype built with Axum, Askama and HTMX. The first
increment previews the missing skills for an example FastAPI project.

Run `cargo run --locked` with a current stable Rust toolchain. Open
<http://127.0.0.1:3000>, select the skills you know and choose **Preview skill
gaps**. Python alone leaves FastAPI. Selecting both clears the list. Uncheck
both to see the full goal again.

The binary embeds the official taxonomy and HTML templates. The browser loads
HTMX from a pinned CDN URL. If the script is unavailable the standard form
still shows the result on a separate page. Each preview uses only the current
selection.

Run `cargo fmt --check`, `cargo check`, `cargo clippy` and `cargo test` to verify.
