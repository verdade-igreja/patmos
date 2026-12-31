"use strict";

const test = require("node:test");
const assert = require("node:assert");
const { openPage } = require("./page.js");

// Every refusal `POST /api/command` can send, and one the page has never heard of.
const REFUSALS = [
  [400, "editing", "refused_editing"],
  [400, "recording", "refused_recording"],
  [400, "not_applicable", "refused_not_applicable"],
  [404, "not_found", "refused_not_found"],
  [429, "rate_limited", "refused_rate"],
  [503, "unavailable", "refused_unavailable"],
  [400, "malformed_json", "refused_other"],
  [400, "unknown_command", "refused_other"],
  [400, "body_too_large", "refused_other"],
  [403, "forbidden", "refused_other"],
  [500, undefined, "refused_other"]
];

for (const lang of ["pt-BR", "en"]) {
  test("each refusal has its line, and a command that works clears it (" + lang + ")", async () => {
    const page = await openPage({ lang });
    for (const [status, error, key] of REFUSALS) {
      assert.ok(page.strings[key], key);
      page.answers.push({ status, body: error ? { error } : undefined });
      await page.click("next");
      assert.strictEqual(page.node("refusal").hidden, false, error);
      assert.strictEqual(page.node("refusal").textContent, page.strings[key], error);
      await page.click("next");
      assert.strictEqual(page.node("refusal").hidden, true, "after " + error);
    }
  });
}

test("the line goes away by itself", async () => {
  const page = await openPage();
  page.answers.push({ status: 400, body: { error: "editing" } });
  await page.click("black");
  assert.strictEqual(page.node("refusal").hidden, false);
  page.elapse();
  assert.strictEqual(page.node("refusal").hidden, true);
});
