// Random orderings of presses, releases, polls, answers, slow sprites, keys and
// focus changes against the browser client (#498, #749), real Chromium, no game
// files. The rule checked at every request: a click or drag is sent only for the
// picture the button was pressed on, a key only for the picture on show. A double
// click is left out: the host checks it against the screen of its first press.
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
  // picture needs a sprite of its own, which may be slow.
  const pictures = {};
  const show = (revision, picture, cityClick) => {
    pictures[revision] = picture;
    const draws = [{ kind: "text", x: 1, y: 1, text: "picture " + picture, size: 9, color: "#fff" }];
    if (picture % 3 === 0)
      draws.push({ kind: "sprite", x: 1, y: 1, w: 2, h: 2, sprite: "s" + revision });
    return {
      revision, phase: "Human", advancing: false, city_click: cityClick, turn: 1, entry: null,
      status: "", assets: "test", width: 1024, fullscreen: false, draws,
    };
  };
  let host = show(1, 1, null);
  // An accepted input or another tab moves the host on, often to the same picture.
  const advance = (request) => {
    let cityClick = host.city_click;
    if (!request) cityClick = random() < 0.5 ? cityClick : null;
    else if (request.input.type === "click") cityClick = random() < 0.6 ? request.id : null;
    else if (!["double_click", "display"].includes(request.input.type)) cityClick = null;
    host = show(host.revision + 1, random() < 0.5 ? host.draws[0].text.split(" ")[1] * 1 : 1 + below(6), cityClick);
  };

  // Held answers, released one at a time in any order.
  const held = [];
  const maybeHold = (share) => (random() < share ? new Promise((r) => held.push(r)) : null);
  const answer = (status, data, buffer) => ({
    ok: status === 200, status,
    json: async () => JSON.parse(JSON.stringify(data)),
    arrayBuffer: async () => buffer,
  });
  const sprite = new ArrayBuffer(24);
  new DataView(sprite).setUint32(0, 2, true);
  new DataView(sprite).setUint32(4, 2, true);

  const violations = [], sent = [];
  let releasing = null, keyPicture = null;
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
    const picture = pictures[request.revision];
    sent.push(type);
    if (["click", "drag"].includes(type) && releasing?.picture !== picture)
      violations.push(`${type} sent for picture ${picture}, pressed on ${releasing?.picture} (press ${releasing?.count})`);
    if (type === "key" && keyPicture !== picture)
      violations.push(`key sent for picture ${picture}, pressed on ${keyPicture}`);
    const current = request.revision === host.revision || type === "display";
    if (current) advance(request);
    const now = host;
    await maybeHold(0.6);
    return current ? answer(200, now) : answer(409, { error: "Stale input" });
  };

  const tag = document.createElement("script");
  tag.textContent = script + "\nwindow.shown = () => paintedFrame && paintedFrame.revision;";
  document.head.append(tag);
  const onShow = () => pictures[shown()] ?? null;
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
      down = { picture: onShow(), count };
      mouse("mousedown", count, random() < 0.1);
    } else if (step < 0.45 && down) {
      releasing = down;
      lastCount = down.count;
      down = null;
      mouse("click", releasing.count);
      releasing = null;
    } else if (step < 0.6) {
      advance(null);
      refresh().catch(() => {});
    } else if (step < 0.7) {
      keyPicture = onShow();
      dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", cancelable: true }));
    } else if (step < 0.75) dispatchEvent(new Event(random() < 0.5 ? "focus" : "blur"));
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
  const thin = ["click", "drag", "double_click", "key"].filter((type) => !(sent[type] >= seeds / 10));
  if (thin.length) console.log("FAIL too few inputs of: " + thin.join(", "));
  console.log(bad.length || thin.length ? `${bad.length} violations` : "PASS no input reached a picture the player was not seeing");
  process.exit(bad.length || thin.length ? 1 : 0);
})();
