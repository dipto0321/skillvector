import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";

test("preview failures announce safe text and clear on retry", () => {
  const page = readFileSync(new URL("../templates/home.html", import.meta.url), "utf8");
  const script = page.match(/<script>([\s\S]*?)<\/script>/)[1];
  const form = new EventTarget();
  const feedback = Object.seal({ textContent: "" });
  const document = { getElementById: id => ({ "preview-form": form, "preview-error": feedback })[id] };
  runInNewContext(script, { document });
  for (const [type, status, message] of [
    ["htmx:responseError", 400, "Select skills from the displayed goal."],
    ["htmx:responseError", 500, "Could not display the preview. Please try again."],
    ["htmx:sendError", 0, "Could not reach SkillVector. Check your connection and try again."],
    ["htmx:timeout", 0, "The preview request timed out. Please try again."],
  ]) {
    const event = new Event(type);
    event.detail = { xhr: { status, responseText: "private diagnostic" } };
    form.dispatchEvent(event);
    assert.equal(feedback.textContent, message);
    form.dispatchEvent(new Event("htmx:beforeRequest"));
    assert.equal(feedback.textContent, "");
  }
});
