import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";

test("workspace layout announces safe HTMX errors and clears on retry", () => {
  const html = readFileSync(new URL("../templates/layout.html", import.meta.url), "utf8");
  const script = html.match(/<script>([\s\S]*?)<\/script>/)[1];
  const listeners = new Map();
  const body = { addEventListener: (name, handler) => listeners.set(name, handler) };
  const error = Object.seal({ textContent: "" });
  const document = { body, querySelector: selector => selector === "#error" ? error : null };
  runInNewContext(script, { document });

  for (const [status, header, expected] of [
    [400, "Select an existing profile and skill.", "Select an existing profile and skill."],
    [500, "private database path", "Workspace unavailable. Please retry."],
  ]) {
    listeners.get("htmx:responseError")({ detail: { xhr: {
      status,
      getResponseHeader: () => header,
    } } });
    assert.equal(error.textContent, expected);
    listeners.get("htmx:beforeRequest")();
    assert.equal(error.textContent, "");
  }
  for (const event of ["htmx:sendError", "htmx:timeout"]) {
    listeners.get(event)();
    assert.match(error.textContent, /Check your connection/);
    listeners.get("htmx:beforeRequest")();
    assert.equal(error.textContent, "");
  }
});
