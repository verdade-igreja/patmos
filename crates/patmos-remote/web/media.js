"use strict";

// Deck image for an OBS Browser Source. The page stays transparent.
// An image is letterboxed, on black unless the URL says bg=transparent.
// Black covers the frame. A song, a video, or nothing live leaves the page clear.
// The picture crossfades in 300 ms. next_media_id is decoded ahead of the step:
// the file route is Cache-Control: no-store, so the decoded element is moved
// on screen instead of requesting the file again.

var CANVAS_W = 1920;
var CANVAS_H = 1080;

var state = {
  source: null,
  retryTimer: 0,
  front: 0,
  current: null,
  generation: 0,
  spare: new Image(),
  spareUrl: "",
  waitingOnSpare: false,
  wantedPreload: null
};

function query() {
  return new URLSearchParams(window.location.search);
}

function fileUrl(id) {
  return "/api/v1/media/" + id + "/file?t=" + encodeURIComponent(query().get("t") || "");
}

function normalizeId(value) {
  var id = Number(value);
  if (!isFinite(id) || id <= 0) return null;
  return id;
}

function fit() {
  var canvas = document.getElementById("canvas");
  var sx = window.innerWidth / CANVAS_W;
  var sy = window.innerHeight / CANVAS_H;
  canvas.style.transform = "scale(" + sx + "," + sy + ")";
}

function applyOptions() {
  if (query().get("bg") === "transparent") {
    document.getElementById("canvas").classList.add("bg-transparent");
  }
}

function layers() {
  return [document.getElementById("layer-a"), document.getElementById("layer-b")];
}

function clearHandlers(img) {
  img.onload = null;
  img.onerror = null;
}

function clearImg(img) {
  clearHandlers(img);
  img.removeAttribute("src");
}

function spareReady(url) {
  return state.spareUrl === url && state.spare.complete && state.spare.naturalWidth > 0;
}

function adoptSpare(layer) {
  var fresh = state.spare;
  var old = layer.querySelector("img");
  fresh.alt = "";
  clearHandlers(fresh);
  layer.replaceChild(fresh, old);
  clearImg(old);
  state.spare = old;
  state.spareUrl = "";
}

function startPreload(id) {
  if (id == null || id === state.current) return;
  var url = fileUrl(id);
  if (state.spareUrl === url) return;
  clearHandlers(state.spare);
  state.spareUrl = url;
  state.spare.src = url;
}

function preloadNext(id) {
  state.wantedPreload = normalizeId(id);
  if (state.waitingOnSpare) return;
  startPreload(state.wantedPreload);
}

function finishSpareWait() {
  state.waitingOnSpare = false;
  startPreload(state.wantedPreload);
}

function loadLayer(layer, url, generation, done) {
  var img = layer.querySelector("img");
  if (img.getAttribute("src") === url && img.complete && img.naturalWidth > 0) {
    done();
    return;
  }
  img.onload = function () {
    if (generation !== state.generation) return;
    clearHandlers(img);
    done();
  };
  img.onerror = function () {
    if (generation !== state.generation) return;
    clearImg(img);
    done();
  };
  if (img.getAttribute("src") !== url) img.src = url;
}

function paint(layer, id, generation, done) {
  if (id == null) {
    clearImg(layer.querySelector("img"));
    done();
    return;
  }
  var url = fileUrl(id);
  if (spareReady(url)) {
    adoptSpare(layer);
    done();
    return;
  }
  if (state.spareUrl === url && !state.spare.complete) {
    state.waitingOnSpare = true;
    state.spare.onload = function () {
      if (generation !== state.generation) return;
      if (spareReady(url)) adoptSpare(layer);
      finishSpareWait();
      done();
    };
    state.spare.onerror = function () {
      if (generation !== state.generation) return;
      finishSpareWait();
      loadLayer(layer, url, generation, done);
    };
    return;
  }
  loadLayer(layer, url, generation, done);
}

function fadeIn(layer) {
  layer.style.transition = "none";
  layer.classList.remove("is-on");
  void layer.offsetWidth;
  layer.style.transition = "";
  void layer.offsetWidth;
  layer.classList.add("is-on");
}

function showImage(id) {
  if (id === state.current) return;
  state.current = id;
  state.generation += 1;
  clearHandlers(state.spare);
  state.waitingOnSpare = false;
  var generation = state.generation;
  var both = layers();
  var incoming = both[1 - state.front];
  var outgoing = both[state.front];
  incoming.classList.add("is-blank");
  paint(incoming, id, generation, function () {
    if (generation !== state.generation) return;
    incoming.classList.toggle("is-blank", id == null);
    fadeIn(incoming);
    outgoing.classList.remove("is-on");
    state.front = 1 - state.front;
  });
}

function deckImageId(live) {
  if (!live || live.kind !== "deck" || !live.media) return null;
  if (live.media.kind !== "image") return null;
  return normalizeId(live.media.id);
}

function applySnapshot(snapshot) {
  var live = snapshot && snapshot.live;
  document.getElementById("black").classList.toggle("is-on", !!(live && live.black));
  showImage(deckImageId(live));
  preloadNext(live && live.next_media_id);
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
    applySnapshot(snapshot);
  });
  source.onerror = function () {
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
