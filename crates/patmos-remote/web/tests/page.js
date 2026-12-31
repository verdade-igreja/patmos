"use strict";

// The phone page's script run against a small stand-in for the browser. It has only what
// app.js touches, so the tests need no packages.

const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const WEB = path.join(__dirname, "..");

function element(tag) {
  const node = {
    tagName: tag,
    children: [],
    attributes: {},
    listeners: {},
    style: {},
    hidden: false,
    disabled: false,
    value: "",
    scrollTop: 0,
    scrollLeft: 0,
    _text: "",
    classes: new Set(),
    get className() { return [...this.classes].join(" "); },
    set className(value) { this.classes = new Set(String(value).split(" ").filter(Boolean)); },
    get textContent() {
      return this._text + this.children.map((child) => child.textContent).join("");
    },
    set textContent(value) { this._text = String(value); this.children = []; },
    get classList() {
      const classes = this.classes;
      return {
        add: (name) => classes.add(name),
        remove: (name) => classes.delete(name),
        contains: (name) => classes.has(name),
        toggle: (name, on) => {
          const next = on === undefined ? !classes.has(name) : !!on;
          if (next) classes.add(name);
          else classes.delete(name);
          return next;
        }
      };
    },
    setAttribute(name, value) { this.attributes[name] = String(value); },
    getAttribute(name) { return name in this.attributes ? this.attributes[name] : null; },
    appendChild(child) { this.children.push(child); return child; },
    addEventListener(type, listener) { this.listeners[type] = listener; },
    querySelector() { return null; },
    querySelectorAll(selector) { return find(this, selector); },
    getBoundingClientRect() { return { top: 0, bottom: 0, left: 0, right: 0 }; },
    blur() {}
  };
  return node;
}

// Class selectors and attribute selectors are all the page asks for.
function matches(node, selector) {
  if (selector.startsWith(".")) return node.classes.has(selector.slice(1));
  const attribute = /^\[([\w-]+)\]$/.exec(selector);
  return !!attribute && attribute[1] in node.attributes;
}

function find(root, selector) {
  const found = [];
  for (const child of root.children) {
    if (matches(child, selector)) found.push(child);
    found.push(...find(child, selector));
  }
  return found;
}

function reply(status, body) {
  return {
    status,
    ok: status >= 200 && status < 300,
    json: () => (body === undefined ? Promise.reject(new Error("empty")) : Promise.resolve(body))
  };
}

const settle = () => new Promise((resolve) => setImmediate(resolve));

// Boots a paired page. `answers` is read for each command; `sent` records them.
async function openPage(options = {}) {
  const lang = options.lang || "pt-BR";
  const nodes = {};
  const sent = [];
  const answers = [];
  const timers = [];
  const document = {
    documentElement: element("html"),
    title: "",
    visibilityState: "visible",
    getElementById(id) { return nodes[id] || (nodes[id] = element(id)); },
    querySelector(selector) {
      if (selector === 'meta[name="patmos-lang"]') {
        const meta = element("meta");
        meta.setAttribute("content", lang);
        return meta;
      }
      return this.getElementById(selector);
    },
    querySelectorAll(selector) {
      return Object.values(nodes).flatMap((node) => find(node, selector));
    },
    createElement: element,
    listeners: {},
    addEventListener(type, listener) { this.listeners[type] = listener; }
  };
  const stored = { "patmos.token": "token" };
  const context = {
    document,
    window: { location: { search: "", pathname: "/", hash: "" }, history: { replaceState() {} } },
    navigator: options.navigator || { userAgent: "Android", languages: [lang] },
    localStorage: {
      getItem: (key) => stored[key] || null,
      setItem: (key, value) => { stored[key] = value; },
      removeItem: (key) => { delete stored[key]; }
    },
    fetch(url, init) {
      if (url.startsWith("/i18n/")) {
        const file = path.join(WEB, "i18n", path.basename(url));
        return Promise.resolve(reply(200, JSON.parse(fs.readFileSync(file, "utf8"))));
      }
      if (url === "/api/state") return Promise.resolve(reply(200, options.state || { revision: 1 }));
      if (url === "/api/command") {
        sent.push(JSON.parse(init.body));
        const next = answers.shift() || { status: 204 };
        return Promise.resolve(reply(next.status, next.body));
      }
      return Promise.resolve(reply(200, options.songs || []));
    },
    EventSource: function () { this.addEventListener = () => {}; this.close = () => {}; },
    URLSearchParams,
    performance: { now: () => 0 },
    requestAnimationFrame: () => 0,
    cancelAnimationFrame: () => {},
    setTimeout: (run, delay) => { timers.push({ run, delay }); return timers.length; },
    clearTimeout: (id) => { if (timers[id - 1]) timers[id - 1].run = null; }
  };
  vm.createContext(context);
  vm.runInContext(fs.readFileSync(path.join(WEB, "app.js"), "utf8"), context);
  await settle();
  await settle();
  return {
    context,
    document,
    sent,
    answers,
    settle,
    node: (id) => document.getElementById(id),
    strings: JSON.parse(fs.readFileSync(path.join(WEB, "i18n", lang + ".json"), "utf8")),
    // Lets every pending timer fire, as if its time had passed.
    elapse() {
      for (const timer of timers.splice(0)) if (timer.run) timer.run();
    },
    async click(id) {
      this.node(id).listeners.click({});
      await settle();
      await settle();
    }
  };
}

module.exports = { openPage, element };
