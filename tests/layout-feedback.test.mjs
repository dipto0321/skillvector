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

test("coach announces generation and transport failure with a keyboard-operable retry", () => {
  const layout = readFileSync(new URL("../templates/layout.html", import.meta.url), "utf8");
  const coach = readFileSync(new URL("../templates/coach.html", import.meta.url), "utf8");
  assert.match(coach, /role="status" id="coach-status"/);
  assert.match(coach, /method="post" action="[^"]+\/coach"/);
  assert.match(coach, /hx-disabled-elt="find button"/);
  assert.match(coach, /hx-sync="this:drop"/);
  assert.match(coach, /<button id="generate-coach">.*Retry AI guidance/);
  const listeners = new Map();
  const status = { textContent: "" };
  const error = { textContent: "" };
  const document = {
    body: { addEventListener: (type, fn) => listeners.set(type, fn) },
    querySelector: selector => selector === "#coach-status" ? status : error,
  };
  runInNewContext(layout.match(/<script>([\s\S]*?)<\/script>/)[1], { document });
  const event = { detail: { elt: { id: "coach-form", isConnected: true }, failed: true } };
  listeners.get("htmx:beforeRequest")(event);
  assert.match(status.textContent, /Generating/);
  listeners.get("htmx:afterRequest")(event);
  assert.match(status.textContent, /Try again/);
  listeners.get("htmx:beforeRequest")(event);
  assert.match(status.textContent, /Generating/);
});
