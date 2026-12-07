"use strict";

// Transparent lower third. EventSource follows /api/v1/events and the browser
// reconnects on its own. A lyric change fades the outgoing line out, then the
// incoming line in. Each leg defaults to 100 ms; ?fade= overrides it, and 0 cuts.
// A dropped connection keeps the last line for 5 s, then hides it.

var HOLD_MS = 5000;
var CANVAS_W = 1920;
var CANVAS_H = 1080;
var DEFAULT_SIZE = 54;
var DEFAULT_LEG_MS = 100;

var state = {
  source: null,
  retryTimer: 0,
  dropTimer: 0,
  fadeTimer: 0,
  token: 0,
  phase: "idle",
  front: 0,
  current: null
};

function query() {
  return new URLSearchParams(window.location.search);
}

function optionPos(value) {
  if (value === "top" || value === "center" || value === "bottom") return value;
  return "bottom";
}

function optionAlign(value) {
  return value === "left" ? "left" : "center";
}

function optionSize(value) {
  var size = Number(value);
  if (!isFinite(size) || size <= 0) return DEFAULT_SIZE;
  return size;
}

function optionFont(value) {
  if (!value) return "";
  var text = String(value).trim();
  if (!text || text.length > 100) return "";
  if (!/^[\p{L}\p{N}\s,'".\-]+$/u.test(text)) return "";
  return text;
}

function fit() {
  var canvas = document.getElementById("canvas");
  var sx = window.innerWidth / CANVAS_W;
  var sy = window.innerHeight / CANVAS_H;
  canvas.style.transform = "scale(" + sx + "," + sy + ")";
}

function applyOptions() {
  var params = query();
  var canvas = document.getElementById("canvas");
  var classes = [
    "pos-" + optionPos(params.get("pos")),
    "align-" + optionAlign(params.get("align"))
  ];
  if (params.get("band") === "0") classes.push("no-band");
  canvas.className = classes.join(" ");
  var size = optionSize(params.get("size"));
  var font = optionFont(params.get("font"));
  var words = canvas.querySelectorAll(".words");
  var i;
  for (i = 0; i < words.length; i += 1) {
    words[i].style.fontSize = size + "px";
    if (font) words[i].style.fontFamily = font + ", Inter, sans-serif";
  }
}

function layers() {
  return [document.getElementById("layer-a"), document.getElementById("layer-b")];
}

function shownText(value) {
  if (value == null) return "";
  var text = String(value);
  return text.trim() ? text : "";
}

function paint(layer, text) {
  layer.querySelector(".words").textContent = text;
  layer.classList.toggle("is-blank", text === "");
}

function legMs() {
  var raw = query().get("fade");
  if (raw == null) return DEFAULT_LEG_MS;
  raw = String(raw).trim();
  if (!/^\d+$/.test(raw)) return DEFAULT_LEG_MS;
  return Number(raw);
}

function clearFadeTimer() {
  if (!state.fadeTimer) return;
  clearTimeout(state.fadeTimer);
  state.fadeTimer = 0;
}

function layerWords(layer) {
  return layer.querySelector(".words").textContent || "";
}

function layerIndex(layer) {
  return layers()[0] === layer ? 0 : 1;
}

function snap(layer, on) {
  layer.style.transition = "none";
  layer.classList.toggle("is-on", on);
}

function cutTo(incoming) {
  var both = layers();
  var i;
  for (i = 0; i < both.length; i += 1) snap(both[i], false);
  void incoming.offsetWidth;
  if (!incoming.classList.contains("is-blank")) snap(incoming, true);
  state.front = layerIndex(incoming);
  state.phase = "idle";
}

function fadeInOnly(incoming, ms, token) {
  snap(incoming, false);
  void incoming.offsetWidth;
  if (incoming.classList.contains("is-blank")) {
    state.front = layerIndex(incoming);
    state.phase = "idle";
    return;
  }
  incoming.style.transition = "opacity " + ms + "ms linear";
  void incoming.offsetWidth;
  incoming.classList.add("is-on");
  state.phase = "in";
  state.fadeTimer = setTimeout(function () {
    if (token !== state.token) return;
    state.front = layerIndex(incoming);
    state.phase = "idle";
    state.fadeTimer = 0;
  }, ms);
}

function fadeOutThenIn(outgoing, incoming, ms, token) {
  snap(incoming, false);
  snap(outgoing, true);
  void outgoing.offsetWidth;
  void incoming.offsetWidth;
  outgoing.style.transition = "opacity " + ms + "ms linear";
  void outgoing.offsetWidth;
  outgoing.classList.remove("is-on");
  state.phase = "out";
  state.fadeTimer = setTimeout(function () {
    if (token !== state.token) return;
    if (incoming.classList.contains("is-blank")) {
      state.front = layerIndex(incoming);
      state.phase = "idle";
      state.fadeTimer = 0;
      return;
    }
    incoming.style.transition = "opacity " + ms + "ms linear";
    void incoming.offsetWidth;
    incoming.classList.add("is-on");
    state.phase = "in";
    state.fadeTimer = setTimeout(function () {
      if (token !== state.token) return;
      state.front = layerIndex(incoming);
      state.phase = "idle";
      state.fadeTimer = 0;
    }, ms);
  }, ms);
}

function showText(value) {
  var next = shownText(value);
  if (next === state.current) return;
  var first = state.current === null;
  state.current = next;
  if (first && next === "") return;
  clearFadeTimer();
  var token = state.token + 1;
  state.token = token;
  // During the fade in, the incoming layer is the line a retarget leaves from.
  if (state.phase === "in") state.front = 1 - state.front;
  state.phase = "idle";
  var both = layers();
  var outgoing = both[state.front];
  var incoming = both[1 - state.front];
  paint(incoming, next);
  var ms = legMs();
  if (ms === 0) {
    cutTo(incoming);
    return;
  }
  if (shownText(layerWords(outgoing)) === "") {
    fadeInOnly(incoming, ms, token);
    return;
  }
  fadeOutThenIn(outgoing, incoming, ms, token);
}

function clearDrop() {
  if (!state.dropTimer) return;
  clearTimeout(state.dropTimer);
  state.dropTimer = 0;
}

function noteDrop() {
  if (state.dropTimer) return;
  state.dropTimer = setTimeout(function () {
    state.dropTimer = 0;
    showText(null);
  }, HOLD_MS);
}

function applySnapshot(snapshot) {
  var live = snapshot && snapshot.live;
  showText(live ? live.on_screen_text : null);
}

function scheduleReconnect() {
  if (state.retryTimer) return;
  state.retryTimer = setTimeout(function () {
    state.retryTimer = 0;
    openStream();
  }, 1000);
}

function openStream() {
  var token = query().get("t") || "";
  if (!token) return;
  if (state.source) {
    state.source.close();
    state.source = null;
  }
  var source;
  try {
    source = new EventSource("/api/v1/events?t=" + encodeURIComponent(token));
  } catch (err) {
    noteDrop();
    scheduleReconnect();
    return;
  }
  state.source = source;
  source.addEventListener("state", function (event) {
    var snapshot;
    try {
      snapshot = JSON.parse(event.data);
    } catch (err) {
      return;
    }
    clearDrop();
    applySnapshot(snapshot);
  });
  source.onopen = function () {
    clearDrop();
  };
  source.onerror = function () {
    noteDrop();
    if (source.readyState === EventSource.CLOSED) {
      if (state.source === source) state.source = null;
      scheduleReconnect();
    }
  };
}

fit();
applyOptions();
window.addEventListener("resize", fit);
openStream();
