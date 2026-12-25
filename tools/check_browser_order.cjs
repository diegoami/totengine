// Random orderings of presses, releases, polls, answers, slow sprites, keys,
// typing, focus changes, failed requests and a second tab's changes against the
// browser client (#498, #749, #752), real Chromium, no game files. The rule
// checked at every request: a click or drag is sent only for the screen the
// button was pressed on, a key only for the screen it was pressed on. A screen
// is the picture and, with a dialog open, the dialog, its focused button and the
// text in its field. A double click is held to the text only: the host checks it
// against the screen of its first press.
// Run: node tools/check_browser_order.cjs [seeds] (a seed is one page, 250 steps).
// TOTENGINE_CLIENT_SOURCE=<dir> takes play.js and play.html from elsewhere.
const { chromium } = require("playwright");
const fs = require("node:fs");
const path = require("node:path");

const source = process.env.TOTENGINE_CLIENT_SOURCE ||
  path.join(__dirname, "..", "crates", "totui", "src", "client");
const seeds = Number(process.argv[2] || 100);
const STEPS = 250;
// The script is injected after the fake host is in place.
const html = fs.readFileSync(path.join(source, "play.html"), "utf8")
  .replace("__TOKEN__", "test-token").replace("__BUILD__", "test")
  .replace(/<script[^>]*play\.js[^>]*><\/script>/, "");
const script = fs.readFileSync(path.join(source, "play.js"), "utf8");

// Runs in the page. Returns the violations and the kinds of input sent.
async function play({ script, seed, steps }) {
  let state = seed * 7919 + 1;
  const random = () => {
    state = Math.imul(state ^ (state >>> 15), state | 1);
    state ^= state + Math.imul(state ^ (state >>> 7), state | 61);
    return ((state ^ (state >>> 14)) >>> 0) / 4294967296;
  };
  const below = (n) => Math.floor(random() * n);

  // The host: one frame per revision, showing one of a few pictures. Every third
  // picture needs a sprite of its own, which may be slow. Pictures 4 to 6 are a
  // dialog with a text field; a new dialog gets a new field id, as in the game.
  const screens = {};
  let dialogs = 0;
  const show = (revision, screen, cityClick) => {
    screens[revision] = screen;
    const draws = [{ kind: "text", x: 1, y: 1, text: "picture " + screen.picture, size: 9, color: "#fff" }];
    if (screen.picture % 3 === 0)
      draws.push({ kind: "sprite", x: 1, y: 1, w: 2, h: 2, sprite: "s" + revision });
    let entry = null;
    if (screen.dialog) {
      entry = { id: "dialog-" + screen.dialog, value: screen.text, x: 200, y: 300, w: 300, h: 40 };
      draws.push({ kind: "text", x: 207, y: 310, text: screen.text, size: 9, color: "#fff" });
      draws.push({ kind: "rect", x: 1 + screen.focus, y: 1, w: 1, h: 1, color: "#fff" });
    }
    return {
      revision, phase: "Human", advancing: false, city_click: cityClick, turn: 1, entry,
      status: "", assets: "test", width: 1024, fullscreen: false, draws,
    };
  };
  const another = () => {
    const picture = 1 + below(6);
    return picture > 3 ? { picture, dialog: ++dialogs, focus: 0, text: "" } : { picture };
  };
  let host = show(1, { picture: 1 }, null);
  // An accepted input or a second tab moves the host on, often to the same screen.
  const advance = (request) => {
    const now = screens[host.revision], input = request?.input;
    let next = now, cityClick = host.city_click;
    if (!request) {
      const what = random();
      if (what < 0.25) next = another();
      else if (what < 0.5 && now.dialog) next = { ...now, text: "other" + below(3) };
      else if (what < 0.6 && now.dialog) next = { ...now, focus: 1 - now.focus };
      if (random() < 0.5) cityClick = null;
    } else if (input.type === "edit") {
      if (now.dialog && input.field === "dialog-" + now.dialog) next = { ...now, text: input.value };
      cityClick = null;
    } else if (input.type === "key" && input.key === "Tab" && now.dialog) {
      next = { ...now, focus: 1 - now.focus };
      cityClick = null;
    } else if (input.type === "click") {
      if (random() < 0.5) next = another();
      cityClick = random() < 0.6 ? request.id : null;
    } else if (!["double_click", "display", "focus"].includes(input.type)) {
      if (random() < 0.5) next = another();
      cityClick = null;
    }
    host = show(host.revision + 1, next, cityClick);
  };
  // What the player sees: the screen painted last, with the field's own text.
  const same = (a, b) => a && b && a.picture === b.picture && a.dialog === b.dialog &&
    a.focus === b.focus && a.text === b.text;
  const name = (a) => (a ? JSON.stringify(a) : "nothing");

  // Held answers, released one at a time in any order.
  const held = [];
  const delayedPresses = new Map();
  const maybeHold = (share) => (random() < share ? new Promise((r) => held.push(r)) : null);
  const answer = (status, data, buffer) => ({
    ok: status === 200, status,
    json: async () => JSON.parse(JSON.stringify(data)),
    arrayBuffer: async () => buffer,
  });
  const sprite = new ArrayBuffer(24);
  new DataView(sprite).setUint32(0, 2, true);
  new DataView(sprite).setUint32(4, 2, true);

  const violations = [], sent = [], receipts = new Set();
  let releasing = null, keyScreen = null, pressingKey = false;
  window.fetch = async (url, options) => {
    if (String(url).startsWith("/sprite")) {
      await maybeHold(0.6);
      return answer(200, null, sprite);
    }
    if (url === "/state") {
      const now = host;
      await maybeHold(0.4);
      return answer(200, now);
    }
    const request = JSON.parse(options.body), type = request.input.type;
    const screen = screens[request.revision];
    const text = document.querySelector("#entry");
    // A resent request keeps its id: judge it once.
    if (!receipts.has("seen" + request.id)) {
      receipts.add("seen" + request.id);
      sent.push(type);
      const press = delayedPresses.get(request.id) || releasing;
      if (["click", "drag"].includes(type) && !same(press?.screen, screen))
        violations.push(`${type} sent for ${name(screen)}, pressed on ${name(press?.screen)} (press ${press?.count})`);
      if (type === "key" && !same(keyScreen, screen))
        violations.push(`key ${request.input.key} sent for ${name(screen)}, pressed on ${name(keyScreen)}`);
      if (type === "double_click" && screen.dialog && !text.hidden && text.value !== screen.text)
        violations.push(`double_click sent for ${name(screen)} while the field shows ${text.value}`);
      if (type === "key" && screen.dialog) sent.push(pressingKey ? "dialog key" : "queued dialog key");
    }
    // The network may fail before the host acts or after.
    const fails = random() < 0.08 ? (random() < 0.5 ? "before" : "after") : null;
    if (fails === "before") throw new TypeError("network");
    const current = request.revision === host.revision || type === "display" || receipts.has(request.id);
    if (current && !receipts.has(request.id)) { receipts.add(request.id); advance(request); }
    if (fails === "after") throw new TypeError("network");
    const now = host;
    await maybeHold(0.6);
    return current ? answer(200, now) : answer(409, { error: "Stale input" });
  };

  const tag = document.createElement("script");
  tag.textContent = script + `
    window.shown = () => paintedFrame && paintedFrame.revision;
    window.delayedClickId = () => typeof pendingFocusClick === "undefined" ? null : pendingFocusClick?.requestId;`;
  document.head.append(tag);
  const text = document.querySelector("#entry");
  const onShow = () => {
    const screen = screens[shown()];
    return screen ? (screen.dialog ? { ...screen, text: text.value } : screen) : null;
  };
  const settle = () => new Promise((r) => setTimeout(r, 0));
  const canvas = document.querySelector("#game");
  const mouse = (type, count, shiftKey = false) => canvas.dispatchEvent(new MouseEvent(type, {
    bubbles: true, button: 0, detail: count, clientX: 54, clientY: 24, shiftKey,
  }));

  let down = null, lastCount = 0;
  await settle();
  for (let n = 0; n < steps; n++) {
    const step = random();
    if (step < 0.25 && !down) {
      const count = lastCount === 1 && random() < 0.7 ? 2 : 1;
      down = { screen: onShow(), count };
      mouse("mousedown", count, random() < 0.1);
    } else if (step < 0.45 && down) {
      releasing = down;
      lastCount = down.count;
      down = null;
      mouse("click", releasing.count);
      // Keep the screen owned by this press even if focus is acknowledged later.
      const delayed = delayedClickId();
      if (delayed != null && !delayedPresses.has(delayed)) delayedPresses.set(delayed, releasing);
      releasing = null;
    } else if (step < 0.55) {
      advance(null);
      refresh().catch(() => {});
    } else if (step < 0.65) {
      keyScreen = onShow();
      const keys = ["Enter", "Enter", "Escape", "Tab"];
      pressingKey = true;
      dispatchEvent(new KeyboardEvent("keydown", { key: keys[below(4)], cancelable: true }));
      pressingKey = false;
    } else if (step < 0.75) {
      if (!text.hidden) {
        text.value += "abc"[below(3)];
        text.dispatchEvent(new Event("input"));
      }
    } else if (step < 0.79) dispatchEvent(new Event(random() < 0.5 ? "focus" : "blur"));
    else if (held.length) held.splice(below(held.length), 1)[0]();
    if (random() < 0.6) await settle();
  }
  return { violations, sent };
}

(async () => {
  const browser = await chromium.launch({
    args: ["--no-sandbox"],
    executablePath: process.env.TOTENGINE_BROWSER_EXECUTABLE,
  });
  const queue = Array.from({ length: seeds }, (_, n) => n);
  const sent = {}, bad = [];
  await Promise.all(Array.from({ length: 4 }, async () => {
    while (queue.length) {
      const seed = queue.shift();
      const page = await browser.newPage({ viewport: { width: 1024, height: 768 } });
      page.on("pageerror", (e) => bad.push(`seed ${seed}: page error: ${e.message}`));
      await page.route("**/*", (route) => route.fulfill({ contentType: "text/html", body: html }));
      await page.goto("http://order.test/");
      const run = await page.evaluate(play, { script, seed, steps: STEPS });
      for (const type of run.sent) sent[type] = (sent[type] || 0) + 1;
      for (const text of run.violations) bad.push(`seed ${seed}: ${text}`);
      await page.close();
    }
  }));
  await browser.close();
  console.log(`${seeds} seeds, ${STEPS} steps each; sent ${JSON.stringify(sent)}`);
  for (const text of bad.slice(0, 10)) console.log("FAIL " + text);
  // A run that sends too little of something would prove nothing about it.
  const thin = ["click", "drag", "double_click", "key", "edit", "dialog key", "queued dialog key"].filter((type) => !(sent[type] >= seeds / 10));
  if (thin.length) console.log("FAIL too few inputs of: " + thin.join(", "));
  console.log(bad.length || thin.length ? `${bad.length} violations` : "PASS no input reached a screen the player was not seeing");
  process.exit(bad.length || thin.length ? 1 : 0);
})();
