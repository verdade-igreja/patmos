"use strict";

const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const { openPage } = require("./page.js");

const WEB = path.join(__dirname, "..");
const HTML = fs.readFileSync(path.join(WEB, "index.html"), "utf8");
const CSS = fs.readFileSync(path.join(WEB, "style.css"), "utf8");

function song(row, extra) {
  return {
    revision: 2,
    run_order: [],
    live: Object.assign({
      item: 1,
      title: "Grande",
      kind: "song",
      sections: [],
      rows: [{ text: "a", step: 0 }, { text: "b", step: 0 }, { text: "c", step: 0 }],
      row
    }, extra)
  };
}

const marks = (page) => page.node("rows").querySelectorAll(".row").map((row) => row.getAttribute("data-mark"));

test("Esconder texto and Tirar anúncios are sent from Mais", async () => {
  const page = await openPage({ state: song(0) });
  await page.click("clear-text");
  await page.click("stop-announcements");
  assert.deepStrictEqual(page.sent, [{ command: "clear_text" }, { command: "stop_announcements" }]);
});

test("the row on air and the one Próximo shows are marked", async () => {
  const page = await openPage({ state: song(0) });
  assert.deepStrictEqual(marks(page), ["No ar", "Próximo →", ""]);
});

test("the last row of a song says it ends there", async () => {
  const page = await openPage({ state: song(2) });
  assert.deepStrictEqual(marks(page), ["", "", "No ar · Fim da música"]);
});

test("hidden text is said in the header and on Mais", async () => {
  const page = await openPage({ state: song(0, { clear_text: true }) });
  assert.strictEqual(page.node("live-status").textContent, "Texto escondido");
  assert.ok(page.node("more-btn").classList.contains("is-on"));
});

test("Roteiro comes before the library", () => {
  assert.ok(HTML.indexOf('id="order"') < HTML.indexOf('id="library"'));
});

test("what is on air is amber, never blue", () => {
  for (const selector of [".row.is-live {", ".order-item.is-live {", ".chip.is-current {"]) {
    const rule = CSS.slice(CSS.indexOf(selector), CSS.indexOf("}", CSS.indexOf(selector)));
    assert.match(rule, /var\(--live/, selector);
    assert.doesNotMatch(rule, /accent/, selector);
  }
});

test("without a wake lock the screen setting is explained until read", async () => {
  const page = await openPage({ state: song(0) });
  assert.strictEqual(page.node("awake").hidden, false);
  await page.click("awake-ok");
  assert.strictEqual(page.node("awake").hidden, true);
  page.context.keepAwake();
  assert.strictEqual(page.node("awake").hidden, true);
});

test("with a wake lock nothing is said", async () => {
  const asked = [];
  const navigator = {
    userAgent: "Android",
    languages: ["pt-BR"],
    wakeLock: {
      request(kind) {
        asked.push(kind);
        return Promise.resolve({ addEventListener() {} });
      }
    }
  };
  const page = await openPage({ state: song(0), navigator });
  assert.deepStrictEqual(asked, ["screen"]);
  assert.strictEqual(page.node("awake").hidden, true);
});
