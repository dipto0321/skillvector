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
    [500, "private database path", "We couldn’t load this workspace. Try again."],
  ]) {
    listeners.get("htmx:responseError")({ detail: { xhr: {
      status,
      getResponseHeader: () => header,
    } } });
    assert.equal(error.textContent, expected);
    listeners.get("htmx:beforeRequest")({ detail: { elt: { id: "other" } } });
    assert.equal(error.textContent, "");
  }
  for (const event of ["htmx:sendError", "htmx:timeout"]) {
    listeners.get(event)();
    assert.match(error.textContent, /Check your connection/);
    listeners.get("htmx:beforeRequest")({ detail: { elt: { id: "other" } } });
    assert.equal(error.textContent, "");
  }
});

test("coach announces generation and transport failure with a keyboard-operable retry", () => {
  const layout = readFileSync(new URL("../templates/layout.html", import.meta.url), "utf8");
  const coach = readFileSync(new URL("../templates/coach_content.html", import.meta.url), "utf8");
  assert.match(coach, /role="status" id="coach-status"/);
  assert.match(coach, /method="post" action="[^"]+\/coach"/);
  assert.doesNotMatch(coach, /hx-disabled-elt|hx-select/);
  assert.match(coach, /hx-sync="this:drop"/);
  assert.match(coach, /<button id="generate-coach"[^>]*>.*Try again/);
  const listeners = new Map();
  const status = { textContent: "" };
  const error = { textContent: "" };
  const document = {
    body: { addEventListener: (type, fn) => listeners.set(type, fn) },
    querySelector: selector => ({ "#coach-status": status, "#error": error })[selector],
  };
  runInNewContext(layout.match(/<script>([\s\S]*?)<\/script>/)[1], { document });
  const button = new Map();
  const form = { id: "coach-form", isConnected: true, querySelector: () => ({
    setAttribute: (k,v) => button.set(k,v), removeAttribute: k => button.delete(k),
  }) };
  const event = { detail: { elt: form, failed: true } };
  listeners.get("htmx:beforeRequest")(event);
  assert.match(status.textContent, /Generating/);
  assert.equal(button.get("aria-disabled"), "true");
  listeners.get("htmx:afterRequest")(event);
  assert.equal(button.has("aria-disabled"), false);
  assert.match(status.textContent, /Try again/);
  listeners.get("htmx:beforeRequest")(event);
  assert.match(status.textContent, /Generating/);
});

test("coach restores focus to the new action or recovery link only for the active panel", () => {
  const layout = readFileSync(new URL("../templates/layout.html", import.meta.url), "utf8");
  const listeners = new Map();
  let active = "outside";
  const controls = new Map();
  const document = { body: { addEventListener: (type, fn) => listeners.set(type, fn) },
    querySelector: selector => controls.get(selector) };
  runInNewContext(layout.match(/<script>([\s\S]*?)<\/script>/)[1], { document });
  for (const [wasFocused, id] of [[true, "#generate-coach"], [true, "#coach-recover"], [false, "#generate-coach"]]) {
    controls.clear();
    controls.set(id, { focus: () => { active = id; } });
    active = "outside";
    const event = { detail: { xhr: {}, target: { id: "coach-content", contains: () => wasFocused }, shouldSwap: true } };
    listeners.get("htmx:beforeSwap")(event);
    listeners.get("htmx:afterSwap")(event);
    assert.equal(active, wasFocused ? id : "outside");
  }
});

test("control borders meet 3:1 contrast against the white surface", () => {
  const css = readFileSync(new URL("../assets/skillvector.css", import.meta.url), "utf8");
  const control = css.match(/--control-border:\s*(#[0-9a-f]{6})/i)[1];
  const luminance = hex => {
    const channels = [1, 3, 5].map(index => parseInt(hex.slice(index, index + 2), 16) / 255)
      .map(value => value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);
    return 0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2];
  };
  const ratio = 1.05 / (luminance(control) + 0.05);
  assert.ok(ratio >= 3, `${control} contrast was ${ratio.toFixed(2)}:1`);
});

test("workspace edits restore the surviving control or its section without taking focus back", () => {
  const layout = readFileSync(new URL("../templates/layout.html", import.meta.url), "utf8");
  const listeners = new Map();
  const body = { addEventListener: (name, handler) => listeners.set(name, handler) };
  const section = { id: "requirements", focus: () => { document.activeElement = section; } };
  const update = { id: "requirement-75-update", closest: () => section,
    focus: () => { document.activeElement = update; } };
  const elements = new Map([[section.id, section]]);
  const document = { body, activeElement: update, getElementById: id => elements.get(id) };
  runInNewContext(layout.match(/<script>([\s\S]*?)<\/script>/)[1], { document });
  for (const [survives, moved] of [[true, false], [false, false], [true, true]]) {
    document.activeElement = update;
    const event = { detail: { target: {id: "main-content", contains: () => true}, xhr: {}, shouldSwap: true } };
    listeners.get("htmx:beforeSwap")(event);
    if (survives) elements.set(update.id, update);
    else elements.delete(update.id);
    const outside = {};
    document.activeElement = moved ? outside : body;
    listeners.get("htmx:afterSettle")(event);
    assert.equal(document.activeElement, moved ? outside : survives ? update : section);
  }
});
