# SkillVector Agent Session Manifest

Sanitized session evidence for the Proxify Hackathon submission. Included under `agent/` after a second-pass security audit; publication still requires human approval.

## Sessions

| Sanitized file | Agent | Verified model(s) | Session date | Relevant activity | Original format |
|---|---|---|---|---|---|
| `codex-2026-12-07T01-32-36.jsonl` | Codex CLI 0.174.0 | `gpt-5.5`, `gpt-6.2-astra`, `gpt-6-luna` | 2026-12-06 19:32 UTC | Increment 1–2 implementation, conventions and initial workspace work | Codex rollout JSONL |
| `codex-2026-12-07T18-30-35.jsonl` | Codex CLI 0.174.0 | `gpt-6.2-astra`, `gpt-6-luna` | 2026-12-07 12:31 UTC | Increment 3 adaptive path, accessibility and tests | Codex rollout JSONL |
| `codex-2026-12-07T22-49-59.jsonl` | Codex CLI 0.174.0 | `codex-auto-review` (base model unverified) | 2026-12-07 16:49 UTC | Short automated review session | Codex rollout JSONL |
| `codex-2026-12-07T23-05-30.jsonl` | Codex CLI 0.174.0 | `gpt-6.2-astra` | 2026-12-07 17:07 UTC | Increment 4 AI Coach implementation and acceptance fixes | Codex rollout JSONL |
| `codex-2026-12-08T16-04-28.jsonl` | Codex CLI 0.174.0 | `gpt-6.2-astra` | 2026-12-08 10:05 UTC | Increment 5 branded UI implementation | Codex rollout JSONL |
| `opencode-2026-12-06-increment-1-review.json` | OpenCode 2.4.6 | `opencode/mimo-v2.6-flash-free` | 2026-12-06 21:09 UTC | Independent Increment 1 Rust implementation review | OpenCode session export JSON |
| `opencode-2026-12-08-release-and-remediation.json` | OpenCode 2.4.6 | `deepseek/deepseek-flash` | 2026-12-08 11:16 UTC | Increment 5 review, remediation, Increment 6, final UX and release preparation | OpenCode session export JSON |

## Redaction summary

Counts are occurrences replaced across the seven sanitized sessions:

| Category | Occurrences |
|---|---:|
| Private filesystem paths | 2,615 |
| Temporary filesystem paths | 1,293 |
| Email addresses | 107 |
| Workspace/project identifiers | 31 |
| Authorization headers / token-like values | 25 |
| Environment secret assignments | 27 |
| Credential-like assignments | 10 |
| Unrelated repository paths | 21 |
| Unrelated project references | 6 |
| Credential-bearing URLs | 1 |
| Private/temporary path keys | 180 |
| Embedded image/attachment payloads | 42 |

Redaction placeholders include `<SKILLVECTOR>`, `<HOME_PATH>`, `<TMP_PATH>`, `[EMAIL_REDACTED]`, `[TOKEN_REDACTED]`, `[REDACTED]`, `[WORKSPACE_ID]`, and `<OTHER_WORKSPACE>`.

## Security findings

- Personal email addresses were present in raw transcripts, including a Gmail domain. Values were redacted.
- Authorization-header-like and environment-assignment values were present. No recognized Groq `gsk_` or OpenAI `sk-` key format remained after sanitization. The authenticity of every token-like value was not independently established. **If any real API key was used during development, rotate it before publication.**
- Private home, temp and unrelated workspace paths were redacted, including absolute paths used as JSON object keys in file-change records. Session chronology and engineering content were retained.
- Embedded image/attachment payloads in the raw transcripts were removed with `[EMBEDDED_IMAGE_REDACTED]`; text chronology remains.
- One credential-bearing URL was replaced with `[CREDENTIAL_URL_REDACTED]`; unrelated project names were replaced with `[UNRELATED_PROJECT]`.
- Committed README screenshots were visually inspected and use synthetic application data only.
- No actual project `.env` file, learner database, private handbook, account credentials or raw session storage directory is included.

## Second-pass verification

All seven sanitized JSON/JSONL files parse successfully. Ordering and session timestamps are preserved. A parsed audit of values and object keys, including nested tool arguments and outputs, found no unredacted emails, home/temp paths, provider-key formats, bearer tokens, credential-bearing URLs, embedded images, unrelated project names, or known workspace IDs. Remaining `account_id`/`project_id`-style matches are field names or already-redacted placeholders, not values.

## Publication history note

The complete application development history through `bbe4f91` is preserved unchanged. This publication branch adds the final sanitized evidence and attribution updates as a new documentation commit. Local-only submission-preparation commits were excluded after a privacy audit found private absolute paths in an early transcript import; the organizer approved excluding unpublished preparation commits. No application commits were rewritten, squashed or rebased, and this branch does not modify application source.

## Missing or unavailable evidence

- OpenCode free-tier review sessions for Increments 2–4 were not retained as separate session records. The worklog records those reviews, but no exact model mapping is available for each increment.
- ChatGPT / ChatGPT Work browser QA has no project-scoped local session logs in this collection.
- Codex model `codex-auto-review` is a review-run label; its underlying base model is not established.
- The OpenCode release/remediation export was a single long-running thread; per-task session boundaries are not separable.

## Recommended submission layout

Included in the submission repository under `agent/` after the second-pass audit. Publication still requires human approval.

```text
AGENTS.md
agent/
  MANIFEST.md
  manifest/
    sessions.json
    redaction-counts.json
  sessions/
    codex-2026-12-07T01-32-36.jsonl
    codex-2026-12-07T18-30-35.jsonl
    codex-2026-12-07T22-49-59.jsonl
    codex-2026-12-07T23-05-30.jsonl
    codex-2026-12-08T16-04-28.jsonl
    opencode-2026-12-06-increment-1-review.json
    opencode-2026-12-08-release-and-remediation.json
```

The README links to this manifest, the session directory, the root `AGENTS.md`, and the official worklog. Timestamps are UTC and model labels come from native session metadata.

## Provenance

- Codex source: project-scoped rollout files under `~/.codex/sessions/2026/12/07` and `2026/12/08`.
- OpenCode source: `opencode session export` against the two SkillVector `session_v2` records.
- Originals were not modified. Raw exports used for sanitization were temporary and are not part of the submission.
