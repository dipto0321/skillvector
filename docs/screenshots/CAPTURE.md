# Screenshot capture guide

These are documentation assets for the local SkillVector build. Do not use real learner data, credentials, terminal history or unrelated browser tabs.

## Prepare an isolated instance

```sh
cd /path/to/skillvector
SKILLPATH_DB="$(mktemp -d)/skillvector-docs.sqlite" GROQ_API_KEY='' cargo run --locked
```

Open <http://127.0.0.1:3000/profiles>. The quick preview is at <http://127.0.0.1:3000/preview>. The empty key forces the deterministic local coach fallback, so no account or live request is needed. For a generated-guidance capture, use a locally configured Groq key instead, but never show the key, `.env` contents or terminal output containing it.

Use synthetic names and goals only. Suggested demo data:

1. Create **Avery Stone**, 4 years of experience, summary “API and SQL practice”, goal **Build a FastAPI service**, type **Project**.
2. Add **FastAPI** as a requirement at **Intermediate**.
3. Add **Python** as a requirement at **Intermediate**.
4. Record **Python** as a current skill at **Beginner**.
5. Mark **Python · Intermediate** study complete. The path should clear Python while the proficiency table still reports Python as **Insufficient**.
6. Create one or two additional synthetic profiles so the directory capture is not empty.

Verify the workspace states before capturing:

- **Gap analysis:** Python is present at Beginner with an Intermediate target; the status is Insufficient.
- **Learning path:** the Python prerequisite is cleared and FastAPI is the next actionable step.
- **Recorded proficiency:** still Beginner for Python; study completion must not silently raise it.
- **Coach:** the local fallback is labeled “Local guidance (not AI-generated)” and the optional focus field is visible.

## Capture set

Use a clean browser window at the stated CSS viewport, 100% zoom, light color scheme and no extensions. Export PNG. For HiDPI captures, use device scale factor 2 and export double the CSS dimensions; keep text crisp.

| Filename | CSS viewport | Export target | Page and state |
|---|---|---|---|
| `01-gap-preview.png` | 1440 × 1100 | 2880 × 2200 at 2× | `/preview` — editable preview analyzed with Python current **Beginner**, Python target **Intermediate**, FastAPI target **Intermediate**. Include the comparison table and Analyze skill gaps button. |
| `02-profile-directory.png` | 1440 × 1000 | 2880 × 2000 at 2× | `/profiles` — two or three synthetic learners with visible goals; include the create-profile panel if it fits cleanly. |
| `03-adaptive-workspace.png` | 1440 × 1200 | 2880 × 2400 at 2× | `/profiles/{id}` — overview metrics, learning path, gap table and next action. Python study is complete but Python proficiency is still Beginner. |
| `04-ai-coach.png` | 1440 × 1000 | 2880 × 2000 at 2× | `/profiles/{id}` coach section — generated guidance, or the clearly labeled local fallback. Show the optional focus field and the current milestone. |
| `05-mobile-workspace.png` | 390 × 844 | 780 × 1688 at 2× | `/profiles/{id}` — mobile workspace with the path and next action readable without horizontal scrolling. |

## Composition rules

- Use synthetic content only. Do not show `.env`, API keys, account menus, local filesystem paths, email addresses or the existing learner database.
- Hide browser bookmarks, extension icons and unrelated tabs.
- Wait for HTMX swaps to settle before capturing; do not show a loading state unless documenting it intentionally.
- Keep one browser theme and one zoom level across the desktop set.
- Prefer the full component over an aggressive crop; preserve headings and context.
- Do not present a mockup or edited reconstruction as a screenshot of the implementation.
- If the live AI path is unavailable, capture the labeled local fallback and state that in the asset notes.

## After capture

1. Place the five PNGs in this directory using the exact filenames above.
2. Verify each image is legible at the published size and contains no private data.
3. Replace the pending-capture table in the root README with Markdown image embeds and descriptive alt text.
4. Recheck every repository-relative image path before committing.
5. Do not commit screenshots from a different revision without confirming the visible behavior still matches the current build.
