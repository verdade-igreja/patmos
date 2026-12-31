"use strict";

var TOKEN_KEY = "patmos.token";
var LANG_KEY = "patmos.lang";
var RING_C = 2 * Math.PI * 15;
var BACKOFF_START = 1000;
var BACKOFF_MAX = 15000;
var TIMING_SLACK_MS = 500;
var REFUSAL_MS = 5000;
var AWAKE_KEY = "patmos.awake";
var REFUSALS = {
  editing: "refused_editing",
  recording: "refused_recording",
  not_applicable: "refused_not_applicable",
  not_found: "refused_not_found",
  rate_limited: "refused_rate",
  unavailable: "refused_unavailable"
};

var app = {
  lang: "pt-BR",
  strings: null,
  token: "",
  pairCode: "",
  connected: false,
  snapshot: null,
  arrivedAt: 0,
  remainingMs: null,
  ringFullMs: null,
  source: null,
  sourceGen: 0,
  backoff: BACKOFF_START,
  retryTimer: 0,
  ringFrame: 0,
  searchTimer: 0,
  searchGen: 0,
  refusalTimer: 0,
  refusalKey: "",
  rowsKey: "",
  liveRow: null,
  chipsKey: "",
  chipShown: null,
  videoPlaying: false,
  videoPositionMs: 0,
  videoDurationMs: 0,
  videoArrivedAt: 0,
  videoFrame: 0,
  wakeLock: null
};

function t(key, vars) {
  var text = app.strings && Object.prototype.hasOwnProperty.call(app.strings, key)
    ? String(app.strings[key])
    : key;
  if (!vars) return text;
  Object.keys(vars).forEach(function (name) {
    text = text.split("{" + name + "}").join(String(vars[name]));
  });
  return text;
}

function readStorage(key) {
  try {
    return localStorage.getItem(key) || "";
  } catch (err) {
    return "";
  }
}

function writeStorage(key, value) {
  try {
    localStorage.setItem(key, value);
  } catch (err) {
    /* private mode */
  }
}

function removeStorage(key) {
  try {
    localStorage.removeItem(key);
  } catch (err) {
    /* private mode */
  }
}

function chosenLang() {
  var saved = readStorage(LANG_KEY);
  if (saved === "pt-BR" || saved === "en") return saved;
  var meta = document.querySelector('meta[name="patmos-lang"]');
  var fromServer = meta ? meta.getAttribute("content") : "";
  if (fromServer === "en" || fromServer === "pt-BR") return fromServer;
  var list = navigator.languages && navigator.languages.length
    ? navigator.languages
    : [navigator.language || "pt-BR"];
  var i;
  for (i = 0; i < list.length; i += 1) {
    var tag = String(list[i] || "").toLowerCase();
    if (tag.indexOf("pt") === 0) return "pt-BR";
    if (tag.indexOf("en") === 0) return "en";
  }
  return "pt-BR";
}

function loadStrings(lang) {
  return fetch("/i18n/" + encodeURIComponent(lang) + ".json", { cache: "no-store" }).then(function (res) {
    if (!res.ok) throw new Error("i18n");
    return res.json();
  }).then(function (data) {
    if (!data || typeof data !== "object") throw new Error("i18n");
    app.strings = data;
  });
}

function applyStaticStrings() {
  if (!app.strings) return;
  document.title = t("title");
  var nodes = document.querySelectorAll("[data-i18n]");
  var i;
  for (i = 0; i < nodes.length; i += 1) {
    nodes[i].textContent = t(nodes[i].getAttribute("data-i18n"));
  }
  var fields = document.querySelectorAll("[data-i18n-placeholder]");
  for (i = 0; i < fields.length; i += 1) {
    fields[i].setAttribute("placeholder", t(fields[i].getAttribute("data-i18n-placeholder")));
  }
  var labels = document.querySelectorAll("[data-i18n-aria]");
  for (i = 0; i < labels.length; i += 1) {
    labels[i].setAttribute("aria-label", t(labels[i].getAttribute("data-i18n-aria")));
  }
}

function markLang() {
  var pt = document.getElementById("lang-pt");
  var en = document.getElementById("lang-en");
  pt.setAttribute("aria-pressed", app.lang === "pt-BR" ? "true" : "false");
  en.setAttribute("aria-pressed", app.lang === "en" ? "true" : "false");
  pt.classList.toggle("is-on", app.lang === "pt-BR");
  en.classList.toggle("is-on", app.lang === "en");
}

function setLang(lang) {
  if (lang !== "pt-BR" && lang !== "en") return;
  app.lang = lang;
  writeStorage(LANG_KEY, lang);
  document.documentElement.lang = lang;
  var meta = document.querySelector('meta[name="patmos-lang"]');
  if (meta) meta.setAttribute("content", lang);
  loadStrings(lang).then(function () {
    applyStaticStrings();
    markLang();
    setConnected(app.connected);
    render();
  });
}

function deviceSummary() {
  var ua = navigator.userAgent || "";
  if (ua.indexOf("iPhone") !== -1) return "iPhone";
  if (ua.indexOf("iPad") !== -1) return "iPad";
  if (ua.indexOf("Android") !== -1) return "Android";
  if (ua.indexOf("Mac OS X") !== -1) return "Mac";
  if (ua.indexOf("Windows") !== -1) return "Windows";
  if (ua.indexOf("CrOS") !== -1) return "Chromebook";
  if (ua.indexOf("Linux") !== -1) return "Linux";
  return "Celular";
}

function pairCode() {
  var code = new URLSearchParams(window.location.search).get("pair");
  return code ? code.trim() : "";
}

function setPairError(text) {
  document.getElementById("pair-error").textContent = text || "";
}

function showPair(code) {
  stopStream();
  app.pairCode = code || "";
  document.getElementById("pair").hidden = false;
  document.getElementById("remote").hidden = true;
  closeMenu();
  closeMore();
  closeSheet();
  var form = document.getElementById("pair-form");
  var need = document.getElementById("pair-need");
  if (app.pairCode) {
    form.hidden = false;
    need.hidden = true;
    document.getElementById("pair-name").value = deviceSummary();
  } else {
    form.hidden = true;
    need.hidden = false;
  }
  setPairError("");
}

function showRemote() {
  document.getElementById("pair").hidden = true;
  document.getElementById("remote").hidden = false;
  keepAwake();
}

// Holds the screen on where the browser allows it, which it does not over plain http. Where it
// does not, a line says which setting of the phone does the same, until it is read.
function keepAwake() {
  var hint = document.getElementById("awake");
  var unread = readStorage(AWAKE_KEY) !== "read";
  if (!navigator.wakeLock || !navigator.wakeLock.request) {
    hint.hidden = !unread;
    return;
  }
  if (app.wakeLock) return;
  navigator.wakeLock.request("screen").then(function (lock) {
    app.wakeLock = lock;
    hint.hidden = true;
    lock.addEventListener("release", function () { app.wakeLock = null; });
  }).catch(function () {
    hint.hidden = !unread;
  });
}

function readAwakeHint() {
  writeStorage(AWAKE_KEY, "read");
  document.getElementById("awake").hidden = true;
}

function forgetToken() {
  app.token = "";
  removeStorage(TOKEN_KEY);
  stopStream();
  setConnected(false);
  showPair("");
}

function pairMessage(status, code) {
  if (code === "expired") return t("pair_expired");
  if (code === "invalid_code" || status === 403) return t("pair_invalid");
  if (code === "rate_limited" || status === 429) return t("pair_rate");
  return t("pair_failed");
}

function onPair(event) {
  event.preventDefault();
  if (!app.pairCode) return;
  var name = document.getElementById("pair-name").value.trim() || deviceSummary();
  var button = document.getElementById("pair-connect");
  button.disabled = true;
  button.textContent = t("pair_working");
  setPairError("");
  fetch("/api/pair", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ code: app.pairCode, name: name })
  }).then(function (res) {
    return res.json().catch(function () {
      return {};
    }).then(function (body) {
      return { status: res.status, body: body };
    });
  }).then(function (result) {
    button.disabled = false;
    button.textContent = t("pair_connect");
    if (result.status === 200 && result.body && typeof result.body.token === "string") {
      storeToken(result.body.token);
      return;
    }
    var code = result.body && result.body.error;
    setPairError(pairMessage(result.status, code));
  }).catch(function () {
    button.disabled = false;
    button.textContent = t("pair_connect");
    setPairError(t("pair_failed"));
  });
}

function storeToken(token) {
  app.token = token;
  writeStorage(TOKEN_KEY, token);
  window.history.replaceState(null, "", window.location.pathname + window.location.hash);
  app.pairCode = "";
  app.backoff = BACKOFF_START;
  showRemote();
  openStream();
}

function stopStream() {
  app.sourceGen += 1;
  if (app.retryTimer) {
    clearTimeout(app.retryTimer);
    app.retryTimer = 0;
  }
  if (app.source) {
    app.source.close();
    app.source = null;
  }
}

function scheduleReconnect() {
  if (app.retryTimer || !app.token) return;
  var delay = app.backoff;
  app.backoff = Math.min(app.backoff * 2, BACKOFF_MAX);
  app.retryTimer = setTimeout(function () {
    app.retryTimer = 0;
    openStream();
  }, delay);
}

function openStream() {
  if (!app.token) return;
  var gen = app.sourceGen + 1;
  app.sourceGen = gen;
  if (app.source) {
    app.source.close();
    app.source = null;
  }
  fetch("/api/state", {
    headers: { Authorization: "Bearer " + app.token },
    cache: "no-store"
  }).then(function (res) {
    if (gen !== app.sourceGen) return null;
    if (res.status === 401) {
      forgetToken();
      return null;
    }
    if (!res.ok) {
      setConnected(false);
      scheduleReconnect();
      return null;
    }
    return res.json();
  }).then(function (snapshot) {
    if (!snapshot || gen !== app.sourceGen) return;
    setConnected(true);
    applySnapshot(snapshot);
    listen(gen);
  }).catch(function () {
    if (gen !== app.sourceGen) return;
    setConnected(false);
    scheduleReconnect();
  });
}

function listen(gen) {
  var source;
  try {
    source = new EventSource("/api/events?t=" + encodeURIComponent(app.token));
  } catch (err) {
    setConnected(false);
    scheduleReconnect();
    return;
  }
  app.source = source;
  var closed = false;
  source.addEventListener("state", function (event) {
    if (closed || gen !== app.sourceGen) return;
    var snapshot;
    try {
      snapshot = JSON.parse(event.data);
    } catch (err) {
      return;
    }
    app.backoff = BACKOFF_START;
    setConnected(true);
    applySnapshot(snapshot);
  });
  source.onerror = function () {
    if (closed || gen !== app.sourceGen) return;
    closed = true;
    source.close();
    if (app.source === source) app.source = null;
    setConnected(false);
    scheduleReconnect();
  };
}

function setConnected(on) {
  app.connected = on;
  var dot = document.getElementById("dot");
  dot.classList.toggle("is-on", on);
  dot.classList.toggle("is-wait", !on);
  dot.setAttribute("aria-label", t(on ? "connected" : "reconnecting"));
  document.getElementById("disconnect").hidden = on;
  if (on) startRing();
  else if (app.ringFrame) {
    cancelAnimationFrame(app.ringFrame);
    app.ringFrame = 0;
  }
  if (!on) stopVideoClock();
  else if (app.videoPlaying) startVideoClock();
  refreshEnabled();
}

function refreshEnabled() {
  var nodes = document.querySelectorAll("[data-command]");
  var i;
  for (i = 0; i < nodes.length; i += 1) {
    nodes[i].disabled = !app.connected;
  }
  // Only a song has words to hide.
  var live = app.snapshot && app.snapshot.live;
  document.getElementById("clear-text").disabled = !app.connected || !live || live.kind !== "song";
}

function haptic() {
  if (!navigator.vibrate) return;
  try {
    navigator.vibrate(10);
  } catch (err) {
    /* some browsers expose vibrate and then refuse the call */
  }
}

function send(body, vibrate) {
  if (!app.connected || !app.token) return;
  if (vibrate) haptic();
  fetch("/api/command", {
    method: "POST",
    headers: {
      Authorization: "Bearer " + app.token,
      "Content-Type": "application/json"
    },
    body: JSON.stringify(body)
  }).then(function (res) {
    if (res.status === 401) {
      forgetToken();
      return null;
    }
    if (res.ok) {
      showRefusal("");
      return null;
    }
    return res.json().catch(function () {
      return {};
    }).then(function (body) {
      showRefusal(REFUSALS[body && body.error] || "refused_other");
    });
  }).catch(function () {
    setConnected(false);
    scheduleReconnect();
  });
}

// The line that says why a tap did nothing. It floats, so nothing moves under the thumb.
function showRefusal(key) {
  if (app.refusalTimer) clearTimeout(app.refusalTimer);
  app.refusalTimer = 0;
  app.refusalKey = key;
  var line = document.getElementById("refusal");
  line.textContent = key ? t(key) : "";
  line.hidden = !key;
  if (key) app.refusalTimer = setTimeout(function () { showRefusal(""); }, REFUSAL_MS);
}

function noteTiming(live) {
  var now = performance.now();
  var reported = null;
  if (live && live.auto_running && typeof live.remaining_ms === "number") {
    reported = live.remaining_ms;
  }
  if (reported == null) {
    app.remainingMs = null;
    app.ringFullMs = null;
    app.arrivedAt = now;
    return;
  }
  var expected = null;
  if (app.remainingMs != null) {
    expected = app.remainingMs - (now - app.arrivedAt);
  }
  var drifted = expected == null || Math.abs(reported - expected) > TIMING_SLACK_MS;
  app.arrivedAt = now;
  app.remainingMs = reported;
  if (drifted || !app.ringFullMs) {
    app.ringFullMs = reported > 0 ? reported : null;
  }
}

function applySnapshot(snapshot) {
  if (!snapshot || typeof snapshot !== "object") return;
  if (app.snapshot && typeof snapshot.revision === "number") {
    if (snapshot.revision < app.snapshot.revision) return;
    if (snapshot.revision === app.snapshot.revision) return;
  }
  noteTiming(snapshot.live || null);
  noteVideo(snapshot.live || null);
  app.snapshot = snapshot;
  render();
  startRing();
}

function noteVideo(live) {
  var video = live && live.video;
  if (!video) {
    app.videoPlaying = false;
    app.videoPositionMs = 0;
    app.videoDurationMs = 0;
    app.videoArrivedAt = performance.now();
    return;
  }
  app.videoPlaying = !!video.playing;
  app.videoPositionMs = typeof video.position_ms === "number" ? video.position_ms : 0;
  app.videoDurationMs = typeof video.duration_ms === "number" ? video.duration_ms : 0;
  app.videoArrivedAt = performance.now();
}

function formatMs(ms) {
  var total = Math.floor((ms < 0 ? 0 : ms) / 1000);
  var minutes = Math.floor(total / 60);
  var seconds = total % 60;
  return minutes + ":" + (seconds < 10 ? "0" : "") + seconds;
}

function videoShownMs() {
  var pos = app.videoPositionMs;
  if (app.videoPlaying) pos += performance.now() - app.videoArrivedAt;
  if (pos < 0) pos = 0;
  var dur = app.videoDurationMs;
  if (dur > 0 && pos > dur) pos = dur;
  return pos;
}

function paintVideoTime() {
  var node = document.getElementById("video-time");
  if (!node) return;
  node.textContent = formatMs(videoShownMs()) + " / " + formatMs(app.videoDurationMs);
}

function startVideoClock() {
  if (app.videoFrame) return;
  var step = function () {
    paintVideoTime();
    if (!app.videoPlaying || !app.connected) {
      app.videoFrame = 0;
      return;
    }
    app.videoFrame = requestAnimationFrame(step);
  };
  app.videoFrame = requestAnimationFrame(step);
}

function stopVideoClock() {
  if (app.videoPlaying) {
    app.videoPositionMs = videoShownMs();
    app.videoArrivedAt = performance.now();
  }
  if (app.videoFrame) cancelAnimationFrame(app.videoFrame);
  app.videoFrame = 0;
}

function paintRing() {
  var circle = document.getElementById("ring-value");
  if (!circle) return 0;
  var left = 0;
  var frac = 0;
  if (app.remainingMs != null && app.ringFullMs) {
    left = app.remainingMs - (performance.now() - app.arrivedAt);
    if (left < 0) left = 0;
    frac = left / app.ringFullMs;
    if (frac > 1) frac = 1;
  }
  circle.style.strokeDasharray = String(RING_C);
  circle.style.strokeDashoffset = String(RING_C * (1 - frac));
  circle.style.stroke = frac > 0 ? "" : "transparent";
  return left;
}

function startRing() {
  if (app.ringFrame) cancelAnimationFrame(app.ringFrame);
  var step = function () {
    var left = paintRing();
    if (left > 0 && app.connected && app.ringFullMs) {
      app.ringFrame = requestAnimationFrame(step);
    } else {
      app.ringFrame = 0;
    }
  };
  step();
}

function el(tag, className, text) {
  var node = document.createElement(tag);
  if (className) node.className = className;
  if (text != null) node.textContent = text;
  return node;
}

function currentSection(live) {
  if (!live) return null;
  if (live.detour && live.detour.length) return live.detour[0];
  if (live.row == null || !live.rows || !live.rows[live.row]) return null;
  var label = live.rows[live.row].section_label;
  if (!label || !live.sections) return null;
  var i;
  for (i = 0; i < live.sections.length; i += 1) {
    if (live.sections[i].label === label) return live.sections[i].index;
  }
  return null;
}

function renderHeader() {
  var snapshot = app.snapshot;
  var live = snapshot && snapshot.live;
  var eventName = snapshot && snapshot.event_name ? snapshot.event_name : t("title");
  document.getElementById("event-name").textContent = eventName;
  document.getElementById("live-title").textContent = live && live.title ? live.title : t("nothing_live");
  var status = [];
  if (live && live.clear_text) status.push(t("text_hidden"));
  if (live && live.detour) status.push(t("detour"));
  document.getElementById("live-status").textContent = status.join(" · ");
}

function stepTitle(label, sections) {
  if (!label) return t("instrumental");
  var i;
  for (i = 0; i < sections.length; i += 1) {
    if (sections[i].label === label && sections[i].name) return sections[i].name;
  }
  return label;
}

function buildRows(scroller, rows, sections) {
  var groups = [];
  var i;
  for (i = 0; i < rows.length; i += 1) {
    var row = rows[i];
    var step = typeof row.step === "number" ? row.step : 0;
    var last = groups[groups.length - 1];
    if (!last || last.step !== step) {
      groups.push({ step: step, label: row.section_label, items: [] });
      last = groups[groups.length - 1];
    }
    last.items.push({ index: i, row: row });
  }
  var g;
  for (g = 0; g < groups.length; g += 1) {
    var group = groups[g];
    var block = el("section", "step");
    var hasText = false;
    var named;
    for (named = 0; named < group.items.length; named += 1) {
      if (group.items[named].row.text) hasText = true;
    }
    // A deck's rows carry the image name and no section. They list like song rows, without
    // the instrumental heading a lyric-less step would get.
    if (!(hasText && !group.label)) {
      block.appendChild(el("h2", null, t("step_heading", {
        n: group.step + 1,
        name: stepTitle(group.label, sections)
      })));
    }
    var r;
    for (r = 0; r < group.items.length; r += 1) {
      var item = group.items[r];
      var text = item.row.text || "";
      if (!text && !item.row.section_label) text = t("instrumental");
      var button = el("button", "row", text);
      button.type = "button";
      button.setAttribute("data-command", "goto");
      button.setAttribute("data-row", String(item.index));
      block.appendChild(button);
    }
    scroller.appendChild(block);
  }
}

// Where Próximo goes from the row on air, and whether a song ends there. Nothing is marked off
// the arrangement, where the computer alone knows the way.
function nextRow(live) {
  if (!live || live.row == null) return { index: null, end: false };
  if (live.row + 1 < live.rows.length) return { index: live.row + 1, end: false };
  return { index: null, end: live.kind === "song" };
}

function markRows(scroller, live) {
  var current = live.row == null ? null : live.row;
  var next = nextRow(live);
  var buttons = scroller.querySelectorAll(".row");
  var i;
  for (i = 0; i < buttons.length; i += 1) {
    var index = Number(buttons[i].getAttribute("data-row"));
    var on = current === index;
    buttons[i].classList.toggle("is-live", on);
    buttons[i].setAttribute("aria-current", on ? "true" : "false");
    var mark = "";
    if (on) mark = next.end ? t("live_badge") + " · " + t("song_end") : t("live_badge");
    else if (next.index === index) mark = t("next_tag");
    buttons[i].classList.toggle("is-next", next.index === index);
    buttons[i].setAttribute("data-mark", mark);
  }
}

function revealLiveRow(index) {
  if (index == null) {
    app.liveRow = null;
    return;
  }
  if (index === app.liveRow) return;
  app.liveRow = index;
  var row = document.querySelector('#rows .row[data-row="' + index + '"]');
  var scroller = document.getElementById("rows");
  if (!row || !scroller) return;
  var rowRect = row.getBoundingClientRect();
  var box = scroller.getBoundingClientRect();
  if (rowRect.top < box.top) scroller.scrollTop -= box.top - rowRect.top;
  else if (rowRect.bottom > box.bottom) scroller.scrollTop += rowRect.bottom - box.bottom;
}

function isLiveVideo() {
  var live = app.snapshot && app.snapshot.live;
  return !!(live && live.video);
}

function renderRows() {
  var scroller = document.getElementById("rows");
  if (isLiveVideo()) {
    app.rowsKey = "";
    app.liveRow = null;
    scroller.textContent = "";
    return;
  }
  var live = app.snapshot && app.snapshot.live;
  var rows = live && live.rows ? live.rows : [];
  if (!rows.length) {
    app.rowsKey = "";
    app.liveRow = null;
    scroller.textContent = "";
    scroller.appendChild(el("p", "empty", live ? t("no_rows") : t("nothing_live")));
    return;
  }
  var sections = live.sections || [];
  var key = rows.map(function (row) {
    return [row.step, row.section_label || "", row.text || "", row.first_of_step ? "1" : "0"].join("\u0001");
  }).join("\u0002") + "\u0003" + sections.map(function (section) {
    return [section.index, section.label || "", section.name || ""].join("\u0001");
  }).join("\u0002");
  var current = live.row == null ? null : live.row;
  if (key !== app.rowsKey) {
    app.rowsKey = key;
    app.liveRow = null;
    scroller.textContent = "";
    buildRows(scroller, rows, sections);
  }
  markRows(scroller, live);
  revealLiveRow(current);
}

function revealChip(current) {
  if (current == null) {
    app.chipShown = null;
    return;
  }
  if (current === app.chipShown) return;
  app.chipShown = current;
  var host = document.getElementById("chips");
  var chip = host.querySelector('.chip[data-section="' + current + '"]');
  if (!chip) return;
  var chipRect = chip.getBoundingClientRect();
  var box = host.getBoundingClientRect();
  if (chipRect.left < box.left) host.scrollLeft -= box.left - chipRect.left;
  else if (chipRect.right > box.right) host.scrollLeft += chipRect.right - box.right;
}

function renderChips() {
  var live = app.snapshot && app.snapshot.live;
  var host = document.getElementById("chips");
  if (isLiveVideo()) {
    host.hidden = true;
    app.chipsKey = "";
    app.chipShown = null;
    host.textContent = "";
    return;
  }
  var sections = live && live.sections ? live.sections : [];
  if (!sections.length) {
    host.hidden = true;
    app.chipsKey = "";
    app.chipShown = null;
    host.textContent = "";
    return;
  }
  host.hidden = false;
  var key = sections.map(function (section) {
    return [section.index, section.label || "", section.name || ""].join("\u0001");
  }).join("\u0002");
  var current = currentSection(live);
  if (key !== app.chipsKey) {
    app.chipsKey = key;
    app.chipShown = null;
    var scroll = host.scrollLeft;
    host.textContent = "";
    var i;
    for (i = 0; i < sections.length; i += 1) {
      var section = sections[i];
      var label = section.label || section.name || String(section.index + 1);
      var button = el("button", "chip", label);
      button.type = "button";
      button.setAttribute("data-command", "section");
      button.setAttribute("data-section", String(section.index));
      if (section.name) button.title = section.name;
      host.appendChild(button);
    }
    host.scrollLeft = scroll;
  }
  var chips = host.querySelectorAll(".chip");
  var c;
  for (c = 0; c < chips.length; c += 1) {
    var on = String(current) === chips[c].getAttribute("data-section");
    chips[c].classList.toggle("is-current", on);
    chips[c].setAttribute("aria-current", on ? "true" : "false");
  }
  revealChip(current);
}

function renderTransport() {
  var live = app.snapshot && app.snapshot.live;
  var video = isLiveVideo();
  document.getElementById("auto").hidden = video;
  document.querySelector(".primary-row").hidden = video;
  var black = document.getElementById("black");
  var auto = document.getElementById("auto");
  var onBlack = !!(live && live.black);
  black.classList.toggle("is-on", onBlack);
  black.setAttribute("aria-pressed", onBlack ? "true" : "false");
  var hidden = !!(live && live.clear_text);
  document.getElementById("more-btn").classList.toggle("is-on", hidden);
  var clear = document.getElementById("clear-text");
  clear.classList.toggle("is-on", hidden);
  clear.setAttribute("aria-pressed", hidden ? "true" : "false");
  var running = !!(live && live.auto_running);
  auto.classList.toggle("is-on", running);
  auto.setAttribute("aria-pressed", running ? "true" : "false");
  var label = t("auto");
  if (running && (live.remaining_ms == null)) label = t("auto") + " — " + t("auto_waiting");
  auto.setAttribute("aria-label", label);
}

function renderVideo() {
  var panel = document.getElementById("video");
  var rows = document.getElementById("rows");
  var on = isLiveVideo();
  panel.hidden = !on;
  rows.hidden = on;
  if (!on) {
    stopVideoClock();
    return;
  }
  var playing = !!(app.snapshot.live.video && app.snapshot.live.video.playing);
  var label = document.getElementById("play-pause-label");
  label.textContent = t(playing ? "pause" : "play");
  var button = document.getElementById("play-pause");
  button.setAttribute("aria-pressed", playing ? "true" : "false");
  button.setAttribute("aria-label", label.textContent);
  paintVideoTime();
  if (playing && app.connected) startVideoClock();
  else stopVideoClock();
}

function orderMeta(item) {
  var parts = [];
  if (item.kind === "video") parts.push(t("kind_video"));
  else if (item.kind === "deck") parts.push(t("kind_deck"));
  else if (item.kind === "image") parts.push(t("kind_image"));
  else if (item.kind === "announcement") parts.push(t("kind_announcement"));
  else if (item.artist) parts.push(item.artist);
  if (item.live) parts.push(t("live_badge"));
  return parts.join(" · ");
}

function songMeta(song, liveMark) {
  var parts = [];
  if (song.artist) parts.push(song.artist);
  if (liveMark) parts.push(t("live_badge"));
  else if (song.has_lyrics === false) parts.push(t("no_lyrics"));
  return parts.join(" · ");
}

function renderSongs(songs) {
  var list = document.getElementById("library");
  list.textContent = "";
  if (!songs.length) {
    list.appendChild(el("p", "empty", t("search_empty")));
    refreshEnabled();
    return;
  }
  var i;
  for (i = 0; i < songs.length; i += 1) {
    var song = songs[i];
    var button = el("button", "song");
    button.type = "button";
    button.setAttribute("data-command", "add_song");
    button.setAttribute("data-song", String(song.id));
    button.appendChild(el("span", "song-title", song.title || ""));
    button.appendChild(el("span", "song-meta", song.line || songMeta(song, false)));
    list.appendChild(button);
  }
  refreshEnabled();
}

function renderOrder() {
  var list = document.getElementById("order");
  var items = app.snapshot && app.snapshot.run_order ? app.snapshot.run_order : [];
  list.textContent = "";
  if (!items.length) {
    list.appendChild(el("p", "empty", t("run_order_empty")));
    refreshEnabled();
    return;
  }
  var i;
  for (i = 0; i < items.length; i += 1) {
    var item = items[i];
    if (item.kind === "section") {
      // A section is a header: it never goes live.
      list.appendChild(el("h3", "order-section", item.title || ""));
      continue;
    }
    if (item.kind === "announcement") {
      // Shown, never sent live from the phone.
      var note = el("div", "order-item is-static");
      note.appendChild(el("span", "song-title", item.title || ""));
      note.appendChild(el("span", "song-meta", orderMeta(item)));
      list.appendChild(note);
      continue;
    }
    var button = el("button", "order-item");
    button.type = "button";
    button.setAttribute("data-command", "go_live");
    button.setAttribute("data-item", String(item.id));
    if (item.live) {
      button.classList.add("is-live");
      button.setAttribute("aria-current", "true");
    }
    button.appendChild(el("span", "song-title", item.title || ""));
    button.appendChild(el("span", "song-meta", orderMeta(item)));
    list.appendChild(button);
  }
  refreshEnabled();
}

function render() {
  renderHeader();
  renderVideo();
  renderRows();
  renderChips();
  renderTransport();
  if (!document.getElementById("sheet").hidden) renderOrder();
  refreshEnabled();
}

function isWhole(value) {
  return typeof value === "number" && isFinite(value) && Math.floor(value) === value;
}

function openMore() {
  closeSheet();
  closeMenu();
  document.getElementById("more").hidden = false;
  document.getElementById("more-btn").setAttribute("aria-expanded", "true");
}

function closeMore() {
  document.getElementById("more").hidden = true;
  var button = document.getElementById("more-btn");
  if (button) button.setAttribute("aria-expanded", "false");
}

function openMenu() {
  closeMore();
  closeSheet();
  document.getElementById("menu").hidden = false;
  document.getElementById("menu-btn").setAttribute("aria-expanded", "true");
  markLang();
}

function closeMenu() {
  document.getElementById("menu").hidden = true;
  var button = document.getElementById("menu-btn");
  if (button) button.setAttribute("aria-expanded", "false");
}

function openSheet() {
  closeMenu();
  closeMore();
  document.getElementById("sheet").hidden = false;
  document.getElementById("songs-btn").setAttribute("aria-expanded", "true");
  renderOrder();
  runSearch();
}

function closeSheet() {
  document.getElementById("sheet").hidden = true;
  var button = document.getElementById("songs-btn");
  if (button) button.setAttribute("aria-expanded", "false");
}

function scheduleSearch() {
  if (app.searchTimer) clearTimeout(app.searchTimer);
  app.searchTimer = setTimeout(runSearch, 200);
}

function runSearch() {
  app.searchTimer = 0;
  if (!app.token) return;
  var query = document.getElementById("search").value.trim();
  var gen = app.searchGen + 1;
  app.searchGen = gen;
  fetch("/api/songs?q=" + encodeURIComponent(query), {
    headers: { Authorization: "Bearer " + app.token },
    cache: "no-store"
  }).then(function (res) {
    if (gen !== app.searchGen) return null;
    if (res.status === 401) {
      forgetToken();
      return null;
    }
    if (!res.ok) return null;
    return res.json();
  }).then(function (songs) {
    if (!songs || gen !== app.searchGen) return;
    renderSongs(Array.isArray(songs) ? songs : []);
  }).catch(function () {
    /* keep the list already on screen */
  });
}

function boot() {
  var ring = document.getElementById("ring-value");
  ring.style.strokeDasharray = String(RING_C);
  ring.style.strokeDashoffset = String(RING_C);
  app.lang = chosenLang();
  document.documentElement.lang = app.lang;
  loadStrings(app.lang).then(function () {
    applyStaticStrings();
    markLang();
    route();
  }).catch(function () {
    route();
  });
}

function route() {
  var code = pairCode();
  app.token = readStorage(TOKEN_KEY);
  if (code) {
    showPair(code);
    return;
  }
  if (app.token) {
    showRemote();
    openStream();
    return;
  }
  showPair("");
}

document.getElementById("pair-form").addEventListener("submit", onPair);
document.getElementById("menu-btn").addEventListener("click", openMenu);
document.getElementById("menu-close").addEventListener("click", closeMenu);
document.getElementById("menu-backdrop").addEventListener("click", closeMenu);
document.getElementById("lang-pt").addEventListener("click", function () { setLang("pt-BR"); });
document.getElementById("lang-en").addEventListener("click", function () { setLang("en"); });
document.getElementById("songs-btn").addEventListener("click", openSheet);
document.getElementById("sheet-close").addEventListener("click", closeSheet);
document.getElementById("sheet-backdrop").addEventListener("click", closeSheet);
document.getElementById("search").addEventListener("input", scheduleSearch);
document.getElementById("prev").addEventListener("click", function () {
  send({ command: "previous" }, true);
});
document.getElementById("next").addEventListener("click", function () {
  send({ command: "next" }, true);
});
document.getElementById("black").addEventListener("click", function () {
  send({ command: "black" }, false);
});
document.getElementById("more-btn").addEventListener("click", openMore);
document.getElementById("more-close").addEventListener("click", closeMore);
document.getElementById("more-backdrop").addEventListener("click", closeMore);
document.getElementById("clear-text").addEventListener("click", function () {
  closeMore();
  send({ command: "clear_text" }, false);
});
document.getElementById("stop-announcements").addEventListener("click", function () {
  closeMore();
  send({ command: "stop_announcements" }, false);
});
document.getElementById("awake-ok").addEventListener("click", readAwakeHint);
document.addEventListener("visibilitychange", function () {
  if (document.visibilityState === "visible" && !document.getElementById("remote").hidden) keepAwake();
});
document.getElementById("play-pause").addEventListener("click", function () {
  send({ command: "play_pause" }, true);
});
document.getElementById("auto").addEventListener("click", function () {
  send({ command: "auto_toggle" }, false);
});
document.getElementById("rows").addEventListener("click", function (event) {
  var button = event.target.closest(".row");
  if (!button || button.disabled) return;
  var row = Number(button.getAttribute("data-row"));
  if (!isWhole(row) || row < 0) return;
  send({ command: "goto", row: row }, false);
});
document.getElementById("chips").addEventListener("click", function (event) {
  var button = event.target.closest(".chip");
  if (!button || button.disabled) return;
  var section = Number(button.getAttribute("data-section"));
  if (!isWhole(section) || section < 0) return;
  send({ command: "section", section: section }, false);
});
document.getElementById("sheet").addEventListener("click", function (event) {
  var add = event.target.closest("[data-song]");
  if (add && !add.disabled) {
    var song = Number(add.getAttribute("data-song"));
    if (isWhole(song)) send({ command: "add_song", song: song }, false);
    return;
  }
  var go = event.target.closest("[data-item]");
  if (!go || go.disabled) return;
  var item = Number(go.getAttribute("data-item"));
  if (!isWhole(item)) return;
  send({ command: "go_live", item: item, row: 0 }, false);
});
document.addEventListener("keydown", function (event) {
  if (event.key !== "Escape") return;
  if (!document.getElementById("menu").hidden) closeMenu();
  else if (!document.getElementById("more").hidden) closeMore();
  else if (!document.getElementById("sheet").hidden) closeSheet();
});

boot();
