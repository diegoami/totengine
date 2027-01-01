// Browser input and artwork reliability (#498, #499, #291), real Chromium
// against a fake host: synthetic frames and sprites, no game files and no
// built binary. Run: node tools/check_browser_paint.cjs
// TOTENGINE_CLIENT_SOURCE=<dir> takes play.js and play.html from elsewhere
// (to show a case failing on an older script).
const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");

const source = process.env.TOTENGINE_CLIENT_SOURCE ||
  path.join(__dirname, "..", "crates", "totui", "src", "client");
const html = fs.readFileSync(path.join(source, "play.html"), "utf8")
  .replace("__TOKEN__", "test-token").replace("__BUILD__", "9.9.9 0000000")
  .replace("__COLOURS__", "--web:#171d16;--web-text:#f4eedb;--field:#121811;--text-field:#f4eedb;");
const script = fs.readFileSync(path.join(source, "play.js"), "utf8");
const origin = "http://paint.test";

// A 2x2 opaque sprite in the host's format: width, height, then RGBA.
const sprite = Buffer.alloc(8 + 16, 255);
sprite.writeUInt32LE(2, 0);
sprite.writeUInt32LE(2, 4);

// Two channels of two samples in the host's format: rate, channels, then 16-bit samples.
const sound = Buffer.alloc(8 + 8);
sound.writeUInt32LE(22050, 0);
sound.writeUInt32LE(2, 4);
sound.writeInt16LE(16384, 8 + 4);

const tone = fs.readFileSync(path.join(__dirname, "../crates/totui/src/client/tests/data/tone.mp3"));

function frame(revision, label, extra = {}) {
  const draws = [{ kind: "text", x: 40, y: 20, text: label, size: 18, color: "#fff" }];
  for (const key of extra.sprites || [])
    draws.push({ kind: "sprite", x: 100, y: 100, w: 32, h: 32, sprite: key });
  return {
    revision, phase: "Human", advancing: false, city_click: null, turn: 1,
    entry: null, status: label, assets: "synthetic", width: 1024, fullscreen: false,
    ...extra, draws,
  };
}
const field = (value) => ({ id: "name", value, x: 200, y: 300, w: 300, h: 40 });

function gate() {
  let open;
  const wait = new Promise((resolve) => { open = resolve; });
  return { wait, open };
}

// One page on a fake host. `host.state` is what GET /state returns, `host.post`
// answers POST /input, `host.sprite(key)` returns an HTTP status (and may
// wait). Every POST body and sprite request time is recorded.
async function open(browser, first, setup = {}) {
  const host = {
    state: first, posts: [], sprites: {},
    post: () => [200, host.state],
    sprite: () => 200,
    ...setup,
  };
  const page = await browser.newPage({ viewport: { width: 1024, height: 768 } });
  host.errors = [];
  page.on("pageerror", (e) => host.errors.push(e.message));
  await page.route("**/*", async (route) => {
    const url = new URL(route.request().url());
    const reply = (status, contentType, body) => route.fulfill({ status, contentType, body });
    if (url.pathname === "/") return reply(200, "text/html", html);
    if (url.pathname === "/play.js") return reply(200, "text/javascript", script);
    if (url.pathname === "/state") return reply(200, "application/json", JSON.stringify(host.state));
    if (url.pathname === "/input") {
      const body = route.request().postDataJSON();
      host.posts.push(body);
      if (host.fail?.(body)) return route.abort();
      const [status, data] = await host.post(body);
      return reply(status, "application/json", JSON.stringify(data));
    }
    if (url.pathname.startsWith("/sprite/")) {
      const key = url.pathname.split("/").pop();
      (host.sprites[key] ||= []).push(Date.now());
      const status = await host.sprite(key);
      return reply(status, "application/octet-stream", status === 200 ? host.picture?.(key) || sprite : "");
    }
    if (url.pathname.startsWith("/sound/")) {
      const name = decodeURIComponent(url.pathname.split("/").pop());
      (host.sounds ||= []).push(name);
      return name === "gone.wav" ? reply(204, "application/octet-stream", "") : reply(200, "application/octet-stream", sound);
    }
    if (url.pathname.startsWith("/music/")) {
      const name = decodeURIComponent(url.pathname.split("/").pop());
      (host.music ||= []).push(name);
      return name === "gone.mp3" ? reply(204, "application/octet-stream", "") : reply(200, "audio/mpeg", tone);
    }
    return reply(404, "text/plain", "");
  });
  await page.addInitScript(() => {
    window.begun = [];
    const start = AudioBufferSourceNode.prototype.start;
    AudioBufferSourceNode.prototype.start = function (at) {
      window.begun.push([this.buffer.length, this.buffer.numberOfChannels, this.buffer.getChannelData(0)[1]]);
      return start.call(this, at);
    };
  });
  await page.goto(origin);
  return { page, host };
}
const painted = (page, revision) => page.waitForFunction(
  (r) => paintedFrame?.revision === r && !busy, revision, { timeout: 8000 });
// A picture of one colour in the host's format.
function plain(w, h, rgba) {
  const out = Buffer.alloc(8 + 4 * w * h);
  out.writeUInt32LE(w, 0);
  out.writeUInt32LE(h, 4);
  for (let i = 0; i < w * h; i++) out.set(rgba, 8 + 4 * i);
  return out;
}
// The script has the newer frame but has not painted it.
const loading = (page, revision) => page.waitForFunction(
  (r) => frame?.revision === r && paintedFrame?.revision !== r, revision, { timeout: 8000 });
const gameplay = (host) => host.posts.filter((p) => !["focus", "display", "tick"].includes(p.input.type));
const settle = (page) => page.waitForTimeout(300);

// Every gameplay input the page can produce.
async function act(page) {
  await page.mouse.click(54, 24);
  await page.keyboard.press("Enter");
  await page.keyboard.press("Escape");
  await page.keyboard.press("b");
  await page.mouse.wheel(0, 200);
}

// A fake host that, like the real one, answers every input with the same
// picture at a higher revision. A click marks itself as the city gesture.
async function same(browser) {
  const world = await open(browser, frame(1, "Map"));
  const { host } = world;
  host.post = (body) => {
    const click = body.input.type === "click" ? body.id : host.state.city_click;
    host.state = { ...host.state, revision: host.state.revision + 1, city_click: click };
    return [200, host.state];
  };
  await world.page.waitForFunction(() => displaySent && frame.revision > 1 && !busy);
  await settle(world.page);
  host.posts.length = 0;
  return world;
}
// Hold the button at one point while `during` happens.
async function press(page, during) {
  await page.mouse.move(54, 24);
  await page.mouse.down();
  await during();
  await page.waitForTimeout(90);
  await page.mouse.up();
}
async function shortPress(page, during) {
  // Keep the gesture below the drag threshold even on a slow runner.
  await page.clock.install();
  await page.clock.pauseAt(new Date(Date.now() + 1000));
  try { await press(page, during); }
  finally { await page.clock.resume(); }
}
async function holdPolls(page) {
  const poll = gate();
  await page.route("**/state", async (route) => {
    await poll.wait;
    await route.fallback();
  });
  return poll;
}
async function expectClicks(page, host, types) {
  await settle(page);
  assert.deepEqual(gameplay(host).map((p) => p.input.type), types,
    await page.locator("#error").textContent());
}

async function holdFocus(page, host) {
  await page.evaluate(() => { dispatchEvent(new Event("blur")); });
  await page.waitForFunction(() => !busy);
  const held = gate(), post = host.post;
  host.post = async (body) => {
    if (body.input.type === "focus" && body.input.focused) await held.wait;
    return post(body);
  };
  const started = page.waitForRequest((request) => request.url().endsWith("/input") &&
    request.postDataJSON()?.input?.type === "focus" && request.postDataJSON().input.focused);
  await page.evaluate(() => { dispatchEvent(new Event("focus")); });
  await started;
  return held;
}

// An open name dialog on a host that, like the real one, draws the text it
// holds and the focused button, and closes on Enter.
async function dialog(browser, value = "") {
  const world = await open(browser, frame(1, "Save game", { entry: field(value) }));
  const { host } = world;
  let now = { value, focus: "Save" };
  host.confirmed = [];
  host.show = (change) => {
    now = { ...now, ...change };
    const next = frame(host.state.revision + 1, "Save game", { entry: field(now.value) });
    next.draws.push({ kind: "text", x: 207, y: 310, text: now.value, size: 20, color: "#fff" });
    next.draws.push({ kind: "rect", x: 1, y: now.focus === "Save" ? 1 : 2, w: 9, h: 9, color: "#fff" });
    host.state = next;
  };
  host.show({});
  host.post = async (body) => {
    await host.hold?.(body);
    const { type, key, value: text } = body.input;
    if (type !== "display" && body.revision !== host.state.revision) return [409, { error: "Stale input" }];
    if (type === "key" && key === "Enter") host.confirmed.push(now.value);
    host.show(type === "edit" ? { value: text } : {});
    return [200, host.state];
  };
  await world.page.waitForFunction(() => displaySent && !busy && frame.revision > 1);
  await settle(world.page);
  host.posts.length = 0;
  return world;
}

const cases = {
  // #498: a poll brings a new screen whose sprite is slow.
  async "input is refused while a polled frame loads"(browser) {
    const held = gate();
    const { page, host } = await open(browser, frame(1, "Old action"), {
      sprite: async () => { await held.wait; return 200; },
    });
    await painted(page, 1);
    await settle(page);
    host.state = frame(2, "New action", { sprites: ["slow"] });
    await loading(page, 2);
    await act(page);
    await settle(page);
    assert.deepEqual(gameplay(host), [], "input reached an unseen screen");
    // A press that starts on the old screen and ends on the new one.
    await page.mouse.move(54, 24);
    await page.mouse.down();
    // Focus, display and opponent ticks keep working at the newest revision.
    // The fake host answers them without a slow sprite, so none stays busy.
    host.post = () => [200, frame(0, "Ignored")];
    await page.evaluate(() => { send({ type: "focus", focused: true }); });
    await settle(page);
    await page.evaluate(() => sendDisplay());
    await settle(page);
    await page.evaluate(() => { send({ type: "tick" }); });
    await settle(page);
    for (const type of ["focus", "display", "tick"])
      assert.ok(host.posts.some((p) => p.input.type === type && p.revision === 2), type + " was dropped");
    host.post = () => [200, host.state];
    held.open();
    await painted(page, 2);
    await page.mouse.up();
    await settle(page);
    assert.deepEqual(gameplay(host), [], "input was replayed against the new screen");
    await page.mouse.click(54, 24);
    await settle(page);
    assert.deepEqual(gameplay(host).map((p) => [p.revision, p.input.type]), [[2, "click"]]);
  },

  // #498: the same when the new screen answers the player's own input, with a
  // text field open (keys and edits are queued while a request is in flight).
  async "keys and edits are not replayed against a loading response"(browser) {
    const held = gate();
    const next = frame(2, "Second dialog", { sprites: ["slow"], entry: field("abc") });
    const { page, host } = await open(browser, frame(1, "First dialog", { entry: field("abc") }), {
      sprite: async () => { await held.wait; return 200; },
    });
    await painted(page, 1);
    await settle(page);
    host.post = () => { host.state = next; return [200, next]; };
    await page.keyboard.press("Enter");
    await loading(page, 2);
    await page.keyboard.press("Enter");
    await page.keyboard.press("Escape");
    await page.locator("#entry").press("z");
    await settle(page);
    held.open();
    await painted(page, 2);
    await settle(page);
    assert.deepEqual(gameplay(host).map((p) => [p.revision, p.input.type]), [[1, "key"]]);
    assert.equal(await page.locator("#entry").inputValue(), "abc", "refused edit stayed on screen");
    host.post = () => [200, next];
    await page.keyboard.press("Enter");
    await settle(page);
    assert.deepEqual(gameplay(host).map((p) => [p.revision, p.input.type]), [[1, "key"], [2, "key"]]);
  },

  // #498: nothing is painted yet.
  async "input is refused before the first paint"(browser) {
    const held = gate();
    const { page, host } = await open(browser, frame(1, "First", { sprites: ["slow"] }), {
      sprite: async () => { await held.wait; return 200; },
    });
    await loading(page, 1);
    await act(page);
    held.open();
    await painted(page, 1);
    await settle(page);
    assert.deepEqual(gameplay(host), []);
  },
  // #499: the first frame's sprite fails once, then the host serves it.
  async "a failed first paint recovers"(browser) {
    let fail = true;
    const { page, host } = await open(browser, frame(1, "Choose", { sprites: ["a"] }), {
      sprite: () => (fail ? 503 : 200),
    });
    await page.waitForFunction(() => error.textContent.includes("Artwork unavailable"));
    fail = false;
    await painted(page, 1);
    assert.equal(await page.locator("#error").textContent(), "", "artwork error stayed");
    assert.ok(host.sprites.a.length === 2, "requests: " + host.sprites.a.length);
    assert.deepEqual(host.posts.filter((p) => p.input.type !== "display"), [], "recovery sent input");
  },

  // #499: the same between two frames, with a choice pending.
  async "a failed transition recovers"(browser) {
    let fail = true;
    const { page, host } = await open(browser, frame(1, "Old screen"), {
      sprite: () => (fail ? 503 : 200),
    });
    await painted(page, 1);
    await settle(page);
    const pending = frame(2, "Choose research", { sprites: ["a"], entry: field("abc") });
    host.post = () => { host.state = pending; return [200, pending]; };
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => error.textContent.includes("Artwork unavailable"));
    // The player still sees the old screen, so nothing may answer the new one.
    await act(page);
    assert.equal(gameplay(host).length, 1);
    fail = false;
    await painted(page, 2);
    assert.equal(await page.locator("#error").textContent(), "", "artwork error stayed");
    assert.equal(await page.locator("#entry").inputValue(), "abc");
    assert.equal(gameplay(host).length, 1, "recovery answered the pending choice");
    assert.equal(host.sprites.a.length, 2);
  },

  // #499: a lasting failure is retried slowly, however often frames arrive.
  async "repeated failures stay on a bounded cadence"(browser) {
    const { page, host } = await open(browser, frame(1, "Old screen"), {
      sprite: () => 503,
    });
    await painted(page, 1);
    host.state = frame(2, "Opponents", { sprites: ["a"] });
    await page.waitForFunction(() => error.textContent.includes("Artwork unavailable"));
    // Many responses carrying the same frame, as during opponent ticks.
    for (let n = 0; n < 40; n++) {
      await page.evaluate(() => { send({ type: "tick" }); });
      await page.waitForTimeout(150);
    }
    const times = host.sprites.a;
    const gaps = times.slice(1).map((t, i) => t - times[i]);
    assert.ok(times.length >= 3, "no retries: " + times.length);
    assert.ok(Math.min(...gaps) >= 1400, "retries too close: " + gaps.join(","));
  },
  // #291: a tab left open across a server restart holds the old launch token.
  async "a refused launch token asks for a reload"(browser) {
    // Mid-opponent round, where the tab would otherwise tick for ever.
    const running = frame(5, "Opponents", { phase: "Opponents", advancing: true });
    const { page, host } = await open(browser, running, {
      post: () => [403, { error: "Origin or launch token differs" }],
    });
    await page.waitForFunction(() => error.textContent.includes("eload this page"));
    // The restarted host counts revisions from zero again.
    host.state = frame(0, "Setup", { phase: "Setup" });
    await settle(page); // a tick already scheduled may still go out
    const posted = host.posts.length;
    await page.waitForTimeout(3400); // two polls
    await page.keyboard.press("Enter");
    await settle(page);
    assert.match(await page.locator("#error").textContent(), /reload this page/i);
    assert.ok(await page.locator("#error").isVisible());
    assert.equal(host.posts.length, posted, "kept sending: " + host.posts.length);
    // #750: the keys the message asks for reach the browser, not the game.
    await page.evaluate(() => {
      window.taken = [];
      addEventListener("keydown", (e) => { taken.push([e.key, e.defaultPrevented]); });
    });
    for (const key of ["F5", "F1", "Escape"])
      await page.evaluate((k) => { dispatchEvent(new KeyboardEvent("keydown", { key: k, cancelable: true })); }, key);
    await page.mouse.click(54, 24);
    await settle(page);
    assert.deepEqual(await page.evaluate(() => taken), [["F5", false], ["F1", false], ["Escape", false]]);
    assert.equal(host.posts.length, posted, "sent after the refusal");
  },

  // #291: the page names its build.
  async "the page shows its build"(browser) {
    const { page } = await open(browser, frame(1, "Screen"));
    await painted(page, 1);
    assert.ok(await page.getByText("ToT Engine 9.9.9 0000000").isVisible());
  },
  // The host raises the revision on every accepted input, focus and display
  // included, without changing the picture. A press must survive that: only
  // what the player sees decides (#498 follow-up).
  async "the click that focuses the window is sent"(browser) {
    const { page, host } = await same(browser);
    const held = await holdFocus(page, host);
    let sent;
    try {
      await page.mouse.click(54, 24);
      assert.deepEqual(gameplay(host), []);
      sent = page.waitForRequest((request) => request.url().endsWith("/input") &&
        request.postDataJSON()?.input?.type === "click", { timeout: 5000 });
    } finally { held.open(); }
    await sent;
    await expectClicks(page, host, ["click"]);
  },

  async "a focus click is discarded if the picture changes or focus is lost"(browser) {
    for (const change of ["picture", "blur"]) {
      const { page, host } = await same(browser);
      const held = await holdFocus(page, host);
      try {
        await page.mouse.click(54, 24);
        if (change === "picture") host.state = frame(host.state.revision + 1, "Different action");
        else await page.evaluate(() => { dispatchEvent(new Event("blur")); });
      } finally { held.open(); }
      await page.waitForFunction(() => !busy && pendingFocus === null);
      await expectClicks(page, host, []);
    }
  },

  async "a double click right after focus opens"(browser) {
    const { page, host } = await same(browser);
    await page.evaluate(() => { dispatchEvent(new Event("blur")); });
    await settle(page);
    await shortPress(page, () => page.evaluate(() => { dispatchEvent(new Event("focus")); }));
    await page.waitForTimeout(50);
    await page.mouse.down({ clickCount: 2 });
    await page.mouse.up({ clickCount: 2 });
    await expectClicks(page, host, ["click", "double_click"]);
  },

  async "a press survives a display answer"(browser) {
    const { page, host } = await same(browser);
    await shortPress(page, () => page.evaluate(() => { sendDisplay(); }));
    await expectClicks(page, host, ["click"]);
  },

  async "a press survives a poll with an identical picture"(browser) {
    const { page, host } = await same(browser);
    await shortPress(page, async () => {
      host.state = { ...host.state, revision: host.state.revision + 1 };
      await page.evaluate(() => refresh());
    });
    await expectClicks(page, host, ["click"]);
  },

  async "a map drag survives an identical picture"(browser) {
    const { page, host } = await same(browser);
    const bump = async () => {
      host.state = { ...host.state, revision: host.state.revision + 1 };
      await painted(page, host.state.revision);
    };
    await page.keyboard.down("Shift");
    await press(page, bump);
    await page.keyboard.up("Shift");
    await settle(page);
    await press(page, async () => { await page.waitForTimeout(450); await bump(); });
    await expectClicks(page, host, ["drag", "drag"]);
  },

  // #749: the second press of a double click whose gesture is no longer valid
  // is an ordinary click, so it too must have started on this picture.
  async "a second press is refused when the screen changed"(browser) {
    for (const invalidate of ["before", "during"]) {
      const { page, host } = await same(browser);
      const escape = async () => {
        await page.evaluate(() => { send({ type: "key", key: "Escape" }); });
        await settle(page);
      };
      await page.mouse.click(54, 24);
      await settle(page);
      host.post = (body) => {
        host.state = { ...host.state, revision: host.state.revision + 1, city_click: null };
        return [200, host.state];
      };
      if (invalidate === "before") await escape();
      await page.mouse.down({ clickCount: 2 });
      if (invalidate === "during") await escape();
      host.state = { ...frame(host.state.revision + 1, "Another screen") };
      await painted(page, host.state.revision);
      host.posts.length = 0;
      await page.mouse.up({ clickCount: 2 });
      await expectClicks(page, host, []);
      // One fresh click then works.
      await page.mouse.click(54, 24);
      await expectClicks(page, host, ["click"]);
    }
  },

  // #752: Enter confirms the text and the dialog the player saw, or nothing.
  async "a queued Enter confirms only the text it was pressed on"(browser) {
    for (const change of ["text", "focus", "nothing"]) {
      const { page, host } = await dialog(browser);
      await page.locator("#entry").fill("alpha");
      await page.waitForFunction(() => !busy && paintedFrame.entry.value === "alpha");
      host.posts.length = 0;
      const held = gate();
      host.hold = (body) => (body.input.type === "display" ? held.wait : null);
      // Any repaint, a poll's included, clears the notice: record each one as it appears (#766).
      await page.evaluate(() => {
        const notice = document.querySelector("#error");
        window.notices = [];
        new MutationObserver(() => notice.textContent && window.notices.push(notice.textContent))
          .observe(notice, { childList: true, characterData: true, subtree: true });
      });
      await page.evaluate(() => { sendDisplay(); });
      await page.locator("#entry").press("Enter");
      // Another tab changes the open dialog before the held request arrives.
      if (change === "text") host.show({ value: "beta" });
      if (change === "focus") host.show({ focus: "Cancel" });
      held.open();
      await page.waitForFunction(() => !busy && pendingKey === null);
      await settle(page);
      assert.deepEqual(gameplay(host).map((p) => p.input.key), change === "nothing" ? ["Enter"] : [], change);
      assert.deepEqual(host.confirmed, change === "nothing" ? ["alpha"] : []);
      if (change === "nothing") continue;
      assert.ok((await page.evaluate(() => window.notices)).some((n) => /changed/.test(n)), change);
      // One fresh Enter confirms what is on show now.
      await page.locator("#entry").press("Enter");
      await settle(page);
      assert.deepEqual(host.confirmed, [change === "text" ? "beta" : "alpha"]);
    }
  },

  async "typing fast and pressing Enter confirms the whole text"(browser) {
    const { page, host } = await dialog(browser);
    host.hold = () => new Promise((r) => setTimeout(r, 40));
    await page.locator("#entry").pressSequentially("checkpoint", { delay: 5 });
    await page.locator("#entry").press("Enter");
    await page.waitForFunction(() => !busy && pendingKey === null && !editPending);
    await settle(page);
    assert.deepEqual(host.confirmed, ["checkpoint"]);
  },

  async "a poll started before typing preserves an edit in flight"(browser) {
    const { page, host } = await dialog(browser);
    const oldFrame = host.state;
    const poll = gate(), edit = gate();
    await page.route("**/state", async (route) => {
      await poll.wait;
      await route.fulfill({ json: oldFrame });
    });
    host.hold = (body) => body.input.type === "edit" ? edit.wait : null;
    try {
      const stateStarted = page.waitForRequest((request) => request.url().endsWith("/state"));
      await page.evaluate(() => { window.pollBeforeTyping = refresh(); });
      await stateStarted;
      const editStarted = page.waitForRequest((request) => request.url().endsWith("/input") &&
        request.postDataJSON()?.input?.value === "a");
      await page.locator("#entry").fill("a");
      await editStarted;
      poll.open();
      await page.evaluate(() => window.pollBeforeTyping);
      assert.equal(await page.locator("#entry").inputValue(), "a");
      await page.locator("#entry").pressSequentially("lpha");
    } finally { poll.open(); edit.open(); }
    await page.waitForFunction(() => !busy && paintedFrame.entry.value === "alpha");
    await page.locator("#entry").press("Enter");
    await settle(page);
    assert.deepEqual(host.confirmed, ["alpha"]);
  },

  // The answer to a first edit arrives while more text waits to be sent: an
  // Enter right then must not confirm the shorter text the host has.
  async "Enter between an answer and the waiting text confirms the whole text"(browser) {
    const { page, host } = await dialog(browser);
    const held = gate();
    const poll = await holdPolls(page);
    host.hold = (body) => (body.input.value === "a" ? held.wait : null);
    const first = page.waitForRequest((request) => request.url().endsWith("/input") &&
      request.postDataJSON()?.input?.value === "a");
    await page.locator("#entry").fill("a");
    await first;
    await page.locator("#entry").fill("alpha");
    await page.waitForFunction(() => busy && editPending && entry.value === "alpha");
    await page.evaluate(() => {
      // Press at the first moment the page is free, or once all is sent.
      const timer = window.setTimeout;
      const press = () => dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", cancelable: true }));
      window.setTimeout = (run, ms, ...rest) => {
        if (ms === 0 && !busy) { window.setTimeout = timer; press(); }
        return timer(run, ms, ...rest);
      };
    });
    held.open();
    await settle(page);
    if (!host.confirmed.length) await page.locator("#entry").press("Enter");
    await page.waitForFunction(() => !busy && pendingKey === null && !editPending);
    poll.open();
    await settle(page);
    assert.deepEqual(host.confirmed, ["alpha"]);
  },

  async "a click is refused when the shown text changed under it"(browser) {
    const { page, host } = await dialog(browser, "old");
    host.fail = (body) => body.input.type === "edit";
    await page.locator("#entry").pressSequentially("er");
    await page.waitForFunction(() => !busy && !editPending);
    host.posts.length = 0;
    await page.mouse.move(54, 24);
    await page.mouse.down();
    await page.evaluate(() => refresh()); // the host still holds "old"
    await page.mouse.up();
    await settle(page);
    assert.equal(await page.locator("#entry").inputValue(), "old");
    assert.deepEqual(gameplay(host), []);
    await page.mouse.click(54, 24);
    await settle(page);
    assert.deepEqual(gameplay(host).map((p) => p.input.type), ["click"]);
  },

  async "text that never reached the host is not confirmed"(browser) {
    for (const act of ["Enter", "click"]) {
      const { page, host } = await dialog(browser, "old");
      // Exercise the failed edit while its text is still visible. A normal
      // poll can restore the host's older text before the confirmation.
      const poll = await holdPolls(page);
      try {
        host.fail = (body) => body.input.type === "edit";
        await page.locator("#entry").pressSequentially("er");
        await page.waitForFunction(() => !busy && !editPending && textUnsent());
        host.posts.length = 0;
        if (act === "Enter") await page.locator("#entry").press("Enter");
        else await page.mouse.click(54, 24);
        await settle(page);
        assert.deepEqual(gameplay(host), [], act + " acted on text the host does not have");
      } finally { poll.open(); }
    }
  },

  // Its two valid outcomes stay: an ordinary click when the picture is the
  // same, and a validated double click although the first click changed it.
  async "a second press still works on an unchanged or validated screen"(browser) {
    const { page, host } = await same(browser);
    await page.mouse.click(54, 24);
    await settle(page);
    await page.evaluate(() => { send({ type: "key", key: "Escape" }); });
    await settle(page);
    await page.mouse.down({ clickCount: 2 });
    await page.mouse.up({ clickCount: 2 });
    await expectClicks(page, host, ["click", "key", "click"]);
    // Held or with Shift, it is still no map drag (#623).
    await page.keyboard.down("Shift");
    await page.mouse.down({ clickCount: 2 });
    await page.waitForTimeout(450);
    await page.mouse.up({ clickCount: 2 });
    await page.keyboard.up("Shift");
    await settle(page);
    assert.ok(!host.posts.some((p) => p.input.type === "drag"), "a second press started a drag");

    const city = await same(browser);
    const held = gate();
    city.host.post = async (body) => {
      if (body.input.type === "click") await held.wait;
      city.host.state = { ...frame(city.host.state.revision + 1, "City selected"), city_click: body.id };
      return [200, city.host.state];
    };
    await city.page.mouse.click(54, 24);
    await city.page.mouse.down({ clickCount: 2 });
    held.open();
    await city.page.waitForFunction(() => !busy);
    await city.page.mouse.up({ clickCount: 2 });
    await expectClicks(city.page, city.host, ["click", "double_click"]);
  },

  // A ground and its soft edges are one picture, put together here from parts that each come once (`Atlas::picture`).
  async "a ground takes its neighbours' edges"(browser) {
    const colours = { "terrain-2-1": [10, 0, 0, 255], "edge-3-0": [0, 20, 0, 255], "edge-s-2": [0, 0, 30, 255] };
    const { page, host } = await open(browser, frame(1, "Map", { sprites: ["terrain-2-1", "terrain-2-1~3..s.9", "terrain-2-1~3..."] }), {
      picture: (key) => plain(...(key.startsWith("terrain") ? [64, 32] : [32, 16]), colours[key]),
      // This sheet has no ground 9.
      sprite: (key) => (key === "edge-9-3" ? 204 : 200),
    });
    await painted(page, 1);
    const at = (key, x, y) => page.evaluate(([k, x, y]) =>
      [...paintedImages.get(k).getContext("2d").getImageData(x, y, 1, 1).data], [key, x, y]);
    const all = "terrain-2-1~3..s.9";
    assert.deepEqual(await at(all, 40, 5), colours["edge-3-0"]);
    assert.deepEqual(await at(all, 63, 15), colours["edge-3-0"]);
    assert.deepEqual(await at(all, 40, 16), colours["terrain-2-1"]);
    assert.deepEqual(await at(all, 31, 31), colours["edge-s-2"]);
    assert.deepEqual(await at(all, 5, 5), colours["terrain-2-1"]);
    assert.deepEqual(await at("terrain-2-1~3...", 5, 20), colours["terrain-2-1"]);
    assert.deepEqual(await at("terrain-2-1", 40, 5), colours["terrain-2-1"]);
    // No composed name is asked of the host, and no part twice.
    assert.deepEqual(Object.keys(host.sprites).sort(), ["edge-3-0", "edge-9-3", "edge-s-2", "terrain-2-1"]);
    assert(Object.values(host.sprites).every((asked) => asked.length === 1));
    assert.deepEqual(host.errors, []);
  },

  // Sounds (#322): each once, none from before the page was opened, none before the first key, and no trouble for the picture.
  async "a sound is heard once and never stops the picture"(browser) {
    const cue = (serial, name) => ({ serial, name });
    const { page, host } = await open(browser, frame(1, "One", { volume: 7, sounds: [cue(1, "old.wav")] }));
    await painted(page, 1);
    const show = async (next) => {
      host.state = next;
      await page.evaluate(() => refresh());
      await painted(page, next.revision);
      await page.waitForTimeout(150);
      return page.evaluate(() => begun.length);
    };
    assert.equal(await show(frame(2, "Two", { volume: 7, sounds: [cue(1, "old.wav"), cue(2, "early.wav")] })), 0);
    assert.match(await page.locator("#hint").textContent(), /Sound begins with your first key/);
    assert.equal(await page.locator("#error").textContent(), "");
    host.state = frame(3, "Three", { volume: 7, sounds: [cue(2, "early.wav")] });
    await page.keyboard.press("c");
    await painted(page, 3);
    assert.equal(await page.locator("#hint").textContent(), "");
    const both = [cue(3, "a b.wav"), cue(4, "gone.wav")];
    assert.equal(await show(frame(4, "Four", { volume: 7, sounds: both })), 1);
    assert.deepEqual(await page.evaluate(() => begun[0]), [2, 2, 0.5]);
    // The same again, silence, then a known file: asked for once.
    assert.equal(await show(frame(5, "Five", { volume: 7, sounds: both })), 1);
    assert.equal(await show(frame(6, "Six", { volume: 0, sounds: [cue(5, "a b.wav")] })), 1);
    assert.equal(await show(frame(7, "Seven", { volume: 7, sounds: [cue(6, "a b.wav")] })), 2);
    assert.deepEqual(host.sounds, ["a b.wav", "gone.wav"]);
    // What goes on and on begins once and stops when the frame names it no more.
    const drums = { drums: cue(7, "a b.wav"), volume: 7 };
    assert.equal(await show(frame(8, "Eight", drums)), 3);
    assert.equal(await show(frame(9, "Nine", drums)), 3);
    assert.equal(await page.evaluate(() => drums.source.loop), true);
    assert.equal(await show(frame(10, "Ten", { volume: 7 })), 3);
    assert.equal(await page.evaluate(() => drums), null);
    for (const [i, odd] of [{ volume: "loud" }, { sounds: 5, volume: 7 }, { sounds: [null], volume: 7 }, {}].entries())
      assert.equal(await show(frame(11 + i, `Odd ${i}`, odd)), 3);
    assert.deepEqual(host.errors, []);
  },

  // Music (#322): the piece the frame names, its end told once with its number, and what cannot be played as such.
  async "a piece of music plays to its end and says so"(browser) {
    const music = (serial, name) => ({ music: { serial, name }, music_volume: 4 });
    const { page, host } = await open(browser, frame(1, "One", music(1, "my tone.mp3")));
    await painted(page, 1);
    assert.match(await page.locator("#hint").textContent(), /first key/);
    const over = () => host.posts.filter((p) => p.input.type === "music_over").map((p) => [p.input.serial, p.input.failed]);
    host.post = (body) => {
      if (body.input.type === "music_over" && body.input.serial === 1) host.state = frame(3, "Three", music(2, "gone.mp3"));
      else if (body.input.type === "music_over") host.state = frame(4, "Four", { music_volume: 4 });
      else host.state = frame(2, "Two", music(1, "my tone.mp3"));
      return [200, host.state];
    };
    await page.keyboard.press("c");
    await page.waitForFunction(() => frame.revision === 4, null, { timeout: 8000 });
    await page.waitForTimeout(300);
    assert.deepEqual(over(), [[1, false], [2, true]]);
    assert.deepEqual(host.music, ["my tone.mp3", "gone.mp3"]);
    // Off, it stops in the middle and says nothing.
    host.state = frame(5, "Five", music(3, "my tone.mp3"));
    await page.evaluate(() => refresh());
    await page.waitForFunction(() => piece?.element && !piece.element.paused, null, { timeout: 5000 });
    const element = await page.evaluateHandle(() => piece.element);
    host.state = frame(6, "Six", { music_volume: 0 });
    await page.evaluate(() => refresh());
    await page.waitForTimeout(500);
    assert.equal(await element.evaluate((e) => e.paused), true);
    assert.equal(over().length, 2);
    assert.deepEqual(host.errors, []);
  },

  // Five at once, each as loud as can be, do not break up; one alone that is not loud stays as it is.
  async "loud sounds together stay below the full loudness"(browser) {
    const { page, host } = await open(browser, frame(1, "One"));
    await painted(page, 1);
    const peak = (sounds, level) => page.evaluate(async ([sounds, level]) => {
      const audio = new OfflineAudioContext(2, 22050, 44100), way = soundWay(audio);
      const buffer = audio.createBuffer(1, 11025, 22050), data = buffer.getChannelData(0);
      for (let i = 0; i < data.length; i++) data[i] = level * (Math.floor(i / 25) % 2 ? 1 : -1);
      for (let n = 0; n < sounds; n++) {
        const source = audio.createBufferSource();
        source.buffer = buffer;
        source.connect(way);
        source.start();
      }
      const out = (await audio.startRendering()).getChannelData(0);
      return out.reduce((most, x) => Math.max(most, Math.abs(x)), 0);
    }, [sounds, level]);
    const [five, one] = [await peak(5, 1), await peak(1, 0.2)];
    assert(five < 0.97 && five > 0.5, `five: ${five}`);
    assert(one > 0.17 && one < 0.23, `one: ${one}`);
    console.log(`     peaks: five loud ones ${five.toFixed(2)}, one quiet one (0.2) ${one.toFixed(2)}`);
    assert.deepEqual(host.errors, []);
  },

  // Tile pictures on the same place are drawn as one, in their order; anything between them, or beside, keeps them apart.
  async "the pictures of a tile are drawn as one"(browser) {
    const colours = { "terrain-9-0": [9, 9, 9, 255], "river-3": [0, 0, 200, 255], "road-1": [200, 0, 0, 255], "terrain-1-0": [0, 90, 0, 255] };
    const on = (key, x) => ({ kind: "sprite", x, y: 200, w: 64, h: 32, sprite: key });
    const first = frame(1, "Map");
    first.draws.push(on("terrain-9-0", 100), on("river-3", 100), on("road-1", 100), on("terrain-1-0", 164), on("road-1", 228),
      { kind: "line", x: 0, y: 0, x2: 5, y2: 5, color: "#fff", width: 1 }, on("river-3", 228));
    const { page, host } = await open(browser, first, {
      picture: (key) => (key === "road-1" ? plain(32, 32, colours[key]) : plain(64, 32, colours[key])),
      // The sheet lacks this ground: what stands on it keeps its size.
      sprite: (key) => (key === "terrain-9-0" ? 204 : 200),
    });
    await painted(page, 1);
    assert.deepEqual(await page.evaluate(() => paintedFrame.draws.filter((d) => d.kind === "sprite").map((d) => d.sprite)),
      ["terrain-9-0+river-3+road-1", "terrain-1-0", "road-1", "river-3"]);
    const at = (x) => page.evaluate(([x]) =>
      [...paintedImages.get("terrain-9-0+river-3+road-1").getContext("2d").getImageData(x, 10, 1, 1).data], [x]);
    assert.deepEqual([await at(10), await at(50)], [colours["road-1"], colours["river-3"]]);
    // The frame itself stays as the host sent it, and each picture is asked for once.
    assert.equal(await page.evaluate(() => frame.draws.filter((d) => d.kind === "sprite").length), 6);
    assert(Object.values(host.sprites).every((asked) => asked.length === 1), JSON.stringify(host.sprites));
    assert.deepEqual(host.errors, []);
  },

  async "letters typed on the start screen all arrive in their order"(browser) {
    // Every answer takes its time, and its pictures take much longer.
    const keys = [];
    let n = 1;
    const { page, host } = await open(browser, frame(1, "search", { typing: true }), {
      post: async (body) => {
        await new Promise((resolve) => setTimeout(resolve, 60));
        if (body.input.type !== "key") return [200, host.state];
        if (body.revision !== n) return [409, { error: "stale" }];
        keys.push(body.input.key);
        const typing = body.input.key !== "Enter";
        host.state = frame(++n, "search" + n, typing ? { typing, sprites: ["title-card-" + n] } : {});
        return [200, host.state];
      },
      sprite: async () => { await new Promise((resolve) => setTimeout(resolve, 700)); return 200; },
    });
    await painted(page, 1);
    await page.waitForFunction(() => !busy);
    for (const key of ["f", "a", "l", "l", "x", "Backspace", "Enter", "q"]) await page.keyboard.press(key);
    await page.waitForFunction(() => !busy && !typedKeys.length && !frame.typing);
    await page.waitForTimeout(200);
    // What was pressed for the search goes no further than it.
    assert.deepEqual(keys, ["f", "a", "l", "l", "x", "Backspace", "Enter"]);
    assert.deepEqual(host.errors, []);
  },

  // A battle goes on by itself: a click, Enter, Esc and the space bar only skip it, any other key is sent.
  async "a battle plays by itself and what skips it is no order"(browser) {
    const word = (text) => ({ kind: "text", x: 300, y: 300, text, size: 18, color: "#fff" });
    const battle = (serial, extra = {}) => ({
      serial, clip: [20, 170, 700, 560], holds: true, boxed: false, stops: [4000],
      scenes: [{ draws: [word("under")], pictures: [{ ms: 2000, draws: [word("one")] }, { ms: 2000, draws: [word("two")] }] }],
      after: [{ ms: 600, draws: [word("won")] }], ...extra,
    });
    const { page, host } = await same(browser);
    const show = async (play, more = {}) => {
      host.state = { ...host.state, revision: host.state.revision + 1, play, ...more };
      host.posts.length = 0;
      await page.evaluate(() => refresh());
      await painted(page, host.state.revision);
      await page.waitForTimeout(350);
    };
    const now = () => page.evaluate(() => { const s = playShows(); return s && [s.under?.[0].text, s.over[0].text]; });
    for (const act of [() => page.mouse.click(300, 400), () => page.keyboard.press("Enter"),
      () => page.keyboard.press("Escape"), () => page.keyboard.press(" ")]) {
      await show(battle(host.state.revision));
      assert.deepEqual(await now(), ["under", "one"]);
      await act();
      assert.deepEqual(await now(), [undefined, "won"], "to what happened");
      // Pressed twice in a hurry: still the battle.
      await act();
      await settle(page);
      assert.equal(gameplay(host).length, 0);
      await page.waitForFunction(() => !play);
      await act();
      await settle(page);
      assert.equal(gameplay(host).length, 1, "afterwards it is an order again");
    }
    await show(battle(host.state.revision));
    await page.keyboard.press("b");
    await settle(page);
    assert.deepEqual(gameplay(host).map((p) => p.input.key), ["b"]);
    assert.equal(await now(), null, "the same frame does not begin it anew");
    // A box waits behind it: no key is an answer to that.
    await show(battle(host.state.revision, { boxed: true, after: [] }));
    await page.keyboard.press("b");
    await settle(page);
    assert.equal(gameplay(host).length, 0);
    // A step is no battle: a click is what it always is.
    await show(battle(host.state.revision, { holds: false, stops: [], after: [] }));
    await page.mouse.click(300, 400);
    await settle(page);
    assert.equal(gameplay(host).length, 1);
    // A press during a battle whose release comes after it is no order either.
    const short = battle(host.state.revision, { stops: [700], after: [] });
    short.scenes[0].pictures = [{ ms: 700, draws: [word("one")] }];
    await show(short);
    await page.mouse.move(300, 400);
    await page.mouse.down();
    await page.waitForFunction(() => !play);
    await page.mouse.up();
    await settle(page);
    assert.equal(gameplay(host).length, 0);
    assert.deepEqual(host.errors, []);
  },

  async "what happened stays longer under the pointer"(browser) {
    const { page, host } = await same(browser);
    const show = async () => {
      const revision = host.state.revision + 1;
      host.state = { ...host.state, revision, play: { serial: revision, clip: [0, 0, 900, 700], holds: true, boxed: false,
        stops: [], scenes: [], after: [{ ms: 700, draws: [], held: [100, 100, 200, 100] }] } };
      await page.evaluate(() => refresh());
      await painted(page, revision);
    };
    const on = () => page.evaluate(() => !!play);
    await page.mouse.move(500, 500);
    await show();
    await page.waitForTimeout(1000);
    assert.equal(await on(), false);
    await page.mouse.move(150, 150);
    await show();
    await page.waitForTimeout(1500);
    assert.equal(await on(), true);
    await page.mouse.move(500, 500);
    await page.waitForTimeout(400);
    assert.equal(await on(), false);
    assert.deepEqual(host.errors, []);
  },

  async "the others wait for a battle, and go on when it is over or skipped"(browser) {
    const { page, host } = await same(browser);
    const pictures = [{ ms: 1500, draws: [] }];
    const begin = async () => {
      const revision = host.state.revision + 1;
      host.state = { ...host.state, revision, phase: "Opponents", advancing: true,
        play: { serial: revision, clip: [0, 0, 9, 9], holds: true, boxed: true, stops: [1500], scenes: [{ draws: [], pictures }], after: [] } };
      host.post = () => {
        host.state = { ...host.state, revision: host.state.revision + 1, phase: "Human", advancing: false, play: undefined };
        return [200, host.state];
      };
      host.posts.length = 0;
      await page.evaluate(() => refresh());
      await painted(page, revision);
    };
    const ticks = () => host.posts.filter((p) => p.input.type === "tick").length;
    await begin();
    await page.waitForTimeout(700);
    assert.equal(ticks(), 0);
    await page.waitForTimeout(1300);
    assert.equal(ticks(), 1);
    await begin();
    await page.keyboard.press("b");
    await page.waitForTimeout(500);
    assert.deepEqual(host.posts.map((p) => p.input.type), ["tick"]);
    assert.deepEqual(host.errors, []);
  },

  async "the page around the picture has the colours of the scheme, and its own again without one"(browser) {
    const { page, host } = await same(browser);
    const look = () => page.evaluate(() => [
      getComputedStyle(document.body).backgroundColor,
      getComputedStyle(document.querySelector("#entry")).color,
    ]);
    const own = ["rgb(23, 29, 22)", "rgb(244, 238, 219)"];
    assert.deepEqual(await look(), own);
    for (const [colours, want] of [
      [{ "--web": "#efe3c6", "--text-field": "#2a170a" }, ["rgb(239, 227, 198)", "rgb(42, 23, 10)"]],
      // What a scheme does not name is not left over from the one before.
      [{ "--web": "#e3e6e9" }, ["rgb(227, 230, 233)", own[1]]],
      [undefined, own],
    ]) {
      host.state = { ...host.state, revision: host.state.revision + 1, page: colours };
      await page.evaluate(() => refresh());
      await painted(page, host.state.revision);
      assert.deepEqual(await look(), want);
    }
    assert.deepEqual(host.errors, []);
  },

  async "a press is refused when only the text field changed"(browser) {
    const { page, host } = await same(browser);
    await press(page, async () => {
      host.state = { ...host.state, revision: host.state.revision + 1, entry: field("new") };
      await painted(page, host.state.revision);
    });
    await expectClicks(page, host, []);
  },
};

(async () => {
  const browser = await chromium.launch({
    args: ["--no-sandbox"],
    executablePath: process.env.TOTENGINE_BROWSER_EXECUTABLE,
  });
  let failed = 0;
  for (const [name, run] of Object.entries(cases)) {
    const pages = browser.contexts().length;
    try {
      await run(browser);
      console.log("PASS " + name);
    } catch (e) {
      failed++;
      console.log("FAIL " + name + ": " + e.message.split("\n").slice(0, 12).join("\n  "));
    }
    for (const context of browser.contexts().slice(pages)) await context.close();
  }
  await browser.close();
  process.exit(failed ? 1 : 0);
})();
