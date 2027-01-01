// The map under the pointer in the browser client: dragged, moved and zoomed with the wheel, turned over on the
// overview. Real Chromium against a fake host that moves its map as the real one does (client/hand.rs), no game files.
// Every case looks at the pixels too: the map has to be under the hand before the host has answered.
// Run: node tools/check_play_input.js
// TOTENGINE_CLIENT_SOURCE=<dir> takes play.js and play.html from elsewhere.
const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");

const source = process.env.TOTENGINE_CLIENT_SOURCE ||
  path.join(__dirname, "..", "crates", "totui", "src", "client");
const html = fs.readFileSync(path.join(source, "play.html"), "utf8")
  .replace("__TOKEN__", "test-token").replace("__BUILD__", "test");
const script = fs.readFileSync(path.join(source, "play.js"), "utf8");
const MAP = [20, 170, 800, 500], SMALL = [900, 40, 100, 100], DISC = [950, 90], UNIT = [300, 400], DOT = [500, 300], BOX = [600, 500, 200, 150];
const LOOKS = ["pan", "zoom", "overview", "scroll", "border", "list_edge", "divide"];
const BARS = [{ place: [20, 670, 800, 12], from: 220, long: 200, round: true }, { place: [820, 170, 12, 500], from: 270, long: 100, round: false }];
const DIVIDE = [880, 145, 140, 9];
const BORDERS = [[0, 158, 1024, 10], [840, 180, 9, 560]];
const pause = (ms) => new Promise((r) => setTimeout(r, ms));

const INKS = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 255, 255]];

class Host {
  constructor(setup) {
    Object.assign(this, {
      // Two pixels high, four wide: red, green, blue and white, and the other way round below.
      picture4: Buffer.from([4, 0, 0, 0, 2, 0, 0, 0, ...[...INKS, ...[...INKS].reverse()].flat()]), asked: [],
      revision: 1, looks: 0, moved: [0, 0], zoom: 1, posts: [], late: 0, across: null, down: [-1e4, 1e4],
      whole: null, wheel: true, box: false, watching: false, picture: "Map", overview: true, map: true, ...setup,
    });
  }
  frame() {
    const [dx, dy] = this.moved;
    const rect = (x, y, w, h, color) => ({ kind: "rect", x, y, w, h, color });
    const at = [DOT[0] + dx, DOT[1] + dy];
    const copies = this.whole ? [-1, 0, 1].map((n) => at[0] + n * this.whole[1]) : [at[0]];
    const shown = copies.filter((x) => !this.whole || (x >= this.whole[0] && x < this.whole[0] + this.whole[1]));
    const draws = [
      rect(0, 0, 1024, 768, "#202020"),
      { kind: "text", x: 30, y: 30, text: this.picture, size: 18, color: "#ffffff" },
      { kind: "map", x: MAP[0], y: MAP[1], w: MAP[2], h: MAP[3] },
      ...shown.map((x) => rect(x - 10, at[1] - 10, 20, 20, "#ff0000")),
      { kind: "map_end" },
      // Over the map, and not moved with it.
      rect(30, 180, 10, 10, "#00ff00"),
    ];
    draws.push(...(this.more || []));
    if (this.box) draws.push(rect(...BOX, "#0000ff"));
    const room = ([low, high], v) => [Math.min(0, low - v), Math.max(0, high - v)];
    return {
      revision: this.revision, phase: this.watching ? "Opponents" : "Human", advancing: this.watching, watching: this.watching,
      wait: 5, city_click: null, turn: 1, entry: null, status: "", assets: "test", width: 1024, fullscreen: false, draws,
      ...(this.play ? { play: this.play, gone: 0 } : {}),
      hand: this.map ? {
        map: MAP, over: this.box ? [BOX] : [], unit: [[UNIT[0] - 20, UNIT[1] - 40, 40, 40]], tile: [[...UNIT, 32, 16]],
        overview: this.overview ? SMALL : null, across: this.across && room(this.across, dx), down: room(this.down, dy),
        whole: this.whole, bars: this.bars || [null, null], borders: this.borders || [null, null], list_edge: this.listEdge || null, divide: this.divide || null, moved: [...this.moved], wheel: this.wheel, scene: this.revision - this.looks,
      } : undefined,
    };
  }
  async post({ input }) {
    if (this.late) await pause(this.late);
    if (LOOKS.includes(input.type)) this.looks++;
    if (input.type === "pan") {
      const { across, down } = this.frame().hand;
      const keep = (v, r) => (r ? Math.min(r[1], Math.max(r[0], v)) : v);
      // Whole pixels, as the real one.
      this.moved = [Math.round(this.moved[0] + keep(input.dx, across)), Math.round(this.moved[1] + keep(input.dy, down))];
    }
    if (input.type === "zoom") this.zoom += input.by;
    this.revision++;
    return this.frame();
  }
  sent(...types) {
    return this.posts.filter((p) => types.includes(p.input.type)).map((p) => p.input);
  }
  // What a player's hand has sent, but not what the page sends by itself.
  orders() {
    return this.posts.map((p) => p.input).filter((i) => !["display", "focus", "tick", "pixels", ...LOOKS].includes(i.type));
  }
}

async function open(browser, setup = {}, viewport = { width: 1024, height: 768 }) {
  const host = new Host(setup), page = await browser.newPage({ viewport });
  host.errors = [];
  page.on("pageerror", (e) => host.errors.push(e.message));
  await page.route("**/*", async (route) => {
    const url = new URL(route.request().url());
    const reply = (contentType, body) => route.fulfill({ status: 200, contentType, body });
    if (url.pathname === "/") return reply("text/html", html);
    if (url.pathname === "/play.js") return reply("text/javascript", script);
    if (url.pathname.startsWith("/sprite/")) {
      host.asked.push(url.pathname.split("/").at(-1));
      return route.fulfill({ status: 200, contentType: "application/octet-stream", body: host.picture4 });
    }
    if (url.pathname === "/state") return reply("application/json", JSON.stringify(host.frame()));
    const body = route.request().postDataJSON();
    host.posts.push({ ...body, at: Date.now() });
    return reply("application/json", JSON.stringify(await host.post(body)));
  });
  await page.goto("http://input.test");
  await page.waitForFunction(() => displaySent && paintedFrame?.revision > 1);
  await pause(100);
  host.posts.length = 0;
  // Stage pixels to those of the page.
  const at = (x, y) => page.evaluate(([x, y]) => {
    const r = canvas.getBoundingClientRect();
    return [r.left + x * scale, r.top + y * scale];
  }, [x, y]);
  return {
    page, host,
    move: async (x, y) => page.mouse.move(...await at(x, y)),
    down: (button = "left") => page.mouse.down({ button }),
    up: (button = "left") => page.mouse.up({ button }),
    rest: async () => {
      await pause(Math.max(250, 5 * host.late));
      assert.deepEqual(host.errors, []);
    },
    // The middle of the red square on the screen, on the stage; nothing where none is seen.
    dot: () => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => {
      const { data, width, height } = ctx.getImageData(0, 0, canvas.width, canvas.height);
      let n = 0, sx = 0, sy = 0;
      for (let i = 0; i < data.length; i += 4)
        if (data[i] > 200 && data[i + 1] < 60 && data[i + 2] < 60) {
          n++;
          sx += (i / 4) % width;
          sy += Math.floor(i / 4 / width);
        }
      done(n ? [((sx / n + 0.5) * stageW) / width, ((sy / n + 0.5) * 768) / height] : null);
    })))),
    says: () => page.evaluate(() => error.textContent),
    cursor: () => page.evaluate(() => getComputedStyle(canvas).cursor),
    close: () => page.close(),
  };
}
function near(a, b, what) {
  assert.ok(a && Math.hypot(a[0] - b[0], a[1] - b[1]) <= 1.5, `${what}: ${a} instead of ${b}`);
}

const cases = {
  async "every button drags the map, at once and with the hand's pointer"(browser) {
    for (const viewport of [{ width: 1024, height: 768 }, { width: 1500, height: 900 }]) {
      for (const button of ["left", "middle", "right"]) {
        // The host takes its time: the picture may not wait for it.
        const p = await open(browser, { late: 300 }, viewport);
        await p.move(100, 600);
        await p.down(button);
        await p.move(140, 590);
        await p.move(220, 560);
        near(await p.dot(), [620, 260], button + " under the hand");
        assert.equal(await p.cursor(), "grabbing");
        assert.deepEqual(p.host.moved, [0, 0], "not answered yet");
        await p.move(250, 550);
        await p.up(button);
        near(await p.dot(), [650, 250], button + " let go");
        assert.notEqual(await p.cursor(), "grabbing");
        await p.rest();
        near(p.host.moved, [150, -50], "the host has it");
        near(await p.dot(), [650, 250], button + " at rest");
        assert.deepEqual(p.host.orders(), [], button);
        const pans = p.host.sent("pan");
        assert.ok(pans.slice(0, -1).every((i) => i.held) && !pans.at(-1).held, JSON.stringify(pans));
        assert.equal(await p.page.evaluate(() => look), null);
        await p.close();
      }
    }
  },
  async "a trembling hand still clicks"(browser) {
    const p = await open(browser);
    await p.move(100, 600);
    await p.down();
    await p.move(103, 602);
    await p.move(98, 599);
    await p.up();
    await p.rest();
    assert.deepEqual(p.host.orders().map((i) => i.type), ["click"]);
    assert.deepEqual(p.host.sent("pan"), []);
    // The other buttons say which they are.
    for (const button of ["middle", "right"]) {
      await p.down(button);
      await p.move(100, 602);
      await p.up(button);
      await p.rest();
    }
    assert.deepEqual(p.host.orders().map((i) => i.type), ["click", "middle_click", "right_click"]);
    assert.deepEqual(p.host.sent("pan"), []);
    await p.close();
  },
  async "a drag from the selected unit stays the Go To"(browser) {
    const p = await open(browser);
    const drag = async (from, held, shift, button = "left") => {
      p.host.posts.length = 0;
      await p.move(...from);
      if (shift) await p.page.keyboard.down("Shift");
      await p.down(button);
      if (shift) await p.page.keyboard.up("Shift");
      await p.move(from[0] + 100, from[1] + 50);
      await pause(held);
      await p.up(button);
      await p.rest();
      return [p.host.orders().map((i) => i.type).join(), p.host.sent("pan").length > 0];
    };
    assert.deepEqual(await drag(UNIT, 450), ["drag", false]);
    assert.deepEqual(await drag(UNIT, 0, true), ["drag", false]);
    assert.deepEqual(await drag([UNIT[0], UNIT[1] - 30], 0), ["drag", false], "however quick");
    assert.deepEqual(await drag(UNIT, 450, false, "right"), ["", true], "the right button moves the map");
    assert.deepEqual(await drag([UNIT[0] + 40, UNIT[1]], 450), ["", true], "beside the unit");
    // Held still elsewhere it is what it was.
    p.host.posts.length = 0;
    await p.move(100, 600);
    await p.down();
    await pause(450);
    await p.up();
    await p.rest();
    assert.deepEqual(p.host.orders().map((i) => i.type), ["drag"]);
    await p.close();
  },
  async "it tells the host at a sensible rate"(browser) {
    const p = await open(browser);
    await p.move(100, 600);
    await p.down("right");
    const begun = Date.now();
    for (let i = 1; Date.now() - begun < 1200; i++) {
      await p.move(100 + (i % 300), 600);
      await pause(4);
    }
    const took = Date.now() - begun, pans = p.host.sent("pan").length;
    assert.ok(pans >= 5 && pans <= took / 60 + 2, `${pans} in ${took} ms`);
    await p.up("right");
    await p.close();
  },
  async "a flat world stops at its edge and a round one goes round"(browser) {
    let p = await open(browser, { across: [-50, 80], down: [0, 40], late: 150 });
    await p.move(100, 400);
    await p.down("right");
    await p.move(400, 500);
    near(await p.dot(), [580, 340], "at the edge before the host says so");
    // The hand comes back: the map waits for it at the edge.
    await p.move(170, 420);
    near(await p.dot(), [570, 320], "back");
    await p.up("right");
    await p.rest();
    near(p.host.moved, [70, 20], "the host");
    await p.close();
    // A world that fits whole, 400 wide in the middle.
    p = await open(browser, { whole: [220, 400], late: 300 });
    await p.move(100, 400);
    await p.down("right");
    await p.move(300, 400);
    near(await p.dot(), [300, 300], "comes in at the other side");
    await p.up("right");
    await p.rest();
    near(await p.dot(), [300, 300], "and the host says the same");
    await p.close();
  },
  async "nothing over the map is moved or takes hold of it"(browser) {
    const p = await open(browser, { box: true, overview: false });
    await p.move(BOX[0] + 20, BOX[1] + 20);
    await p.down();
    await p.move(300, 600);
    await p.up();
    await p.rest();
    assert.deepEqual(p.host.sent("pan"), []);
    assert.equal(p.host.orders().length, 0, "and it is no click on the map");
    // Nor from beside the map, nor from the unit to beside the map; within the box it is a click.
    for (const [from, to, clicks] of [[[500, 40], [300, 600], 0], [UNIT, [500, 40], 0], [[620, 520], [700, 560], 1]]) {
      p.host.posts.length = 0;
      await p.move(...from);
      await p.down();
      await p.move(...to);
      await p.up();
      await p.rest();
      assert.equal(p.host.orders().length, clicks, from + " to " + to);
    }
    p.host.posts.length = 0;
    // Beside the box, while it waits for its answer.
    await p.move(100, 600);
    await p.down();
    await p.move(200, 600);
    const pixels = await p.page.evaluate(([x, y]) => {
      const dots = scale * devicePixelRatio, at = (x, y) => [...ctx.getImageData(x * dots, y * dots, 1, 1).data];
      return [at(x, y), at(35, 185)];
    }, [BOX[0] + 5, BOX[1] + 5]);
    assert.deepEqual(pixels, [[0, 0, 255, 255], [0, 255, 0, 255]]);
    await p.up();
    await p.rest();
    near(p.host.moved, [100, 0], "beside the box");
    await p.close();
  },
  async "the wheel zooms at the pointer and with Shift it moves the map"(browser) {
    const p = await open(browser, { late: 60 });
    await p.move(200, 400);
    // Faster than the host answers: none is lost.
    for (let i = 0; i < 5; i++) await p.page.mouse.wheel(0, -120);
    await p.rest();
    assert.equal(p.host.zoom, 6);
    assert.ok(p.host.sent("zoom").every((i) => Math.abs(i.x - 200) < 1 && Math.abs(i.y - 400) < 1));
    await p.page.mouse.wheel(0, 120);
    await p.rest();
    assert.equal(p.host.zoom, 5);
    await p.page.keyboard.down("Shift");
    await p.page.mouse.wheel(0, 100);
    await p.page.mouse.wheel(0, 100);
    near(await p.dot(), [300, 300], "at once");
    await p.page.keyboard.up("Shift");
    await p.rest();
    near(p.host.moved, [-200, 0], "across");
    assert.equal(p.host.sent("pan").at(-1).held, false);
    // A touchpad's two fingers, to the side.
    await p.page.mouse.wheel(-30, 5);
    await p.rest();
    near(p.host.moved, [-170, -5], "both ways");
    assert.equal(p.host.zoom, 5);
    assert.deepEqual(p.host.orders(), []);
    // Beside the map, and where a list has it.
    await p.move(900, 400);
    await p.page.mouse.wheel(0, 120);
    await p.rest();
    p.host.wheel = false;
    p.host.revision++;
    await p.page.evaluate(() => refresh());
    await p.move(200, 400);
    await p.page.mouse.wheel(0, 120);
    await p.rest();
    assert.deepEqual(p.host.orders().map((i) => [i.type, i.delta]), [["wheel", 1], ["wheel", 1]]);
    await p.close();
  },
  async "a drag on the overview takes the view along"(browser) {
    const p = await open(browser, { late: 20 });
    await p.move(DISC[0] - 20, DISC[1]);
    const begun = Date.now();
    await p.down();
    for (let i = 0; i <= 20; i++) {
      await p.move(DISC[0] - 20 + 2 * i, DISC[1] + i);
      await pause(15);
    }
    await p.up();
    const took = Date.now() - begun;
    await p.rest();
    const seen = p.host.sent("overview");
    // One in LOOK_MS at most, for as long as the hand really took on this machine; and the first and the last.
    const most = Math.floor(took / 60) + 2;
    assert.ok(seen.length >= 3 && seen.length <= most, `${seen.length} in ${took} ms, at most ${most}`);
    near([seen.at(-1).x, seen.at(-1).y], [DISC[0] + 20, DISC[1] + 20], "the last place");
    assert.deepEqual(p.host.orders(), []);
    // A click there is a click.
    await p.down();
    await p.up();
    await p.rest();
    assert.deepEqual(p.host.orders().map((i) => i.type), ["click"]);
    await p.close();
  },
  async "the scroll bars and the borders are dragged with the left button"(browser) {
    const p = await open(browser, { bars: BARS, borders: BORDERS, late: 20 });
    const drag = async (from, to, button) => {
      p.host.posts.length = 0;
      await p.move(...from);
      await p.down(button);
      await p.rest();
      const pressed = p.host.sent(...LOOKS);
      for (let i = 1; i <= 5; i++) await p.move(from[0] + (to[0] - from[0]) * i / 5, from[1] + (to[1] - from[1]) * i / 5);
      await p.up(button);
      await p.rest();
      assert.deepEqual(p.host.orders().filter((i) => i.type !== "click"), []);
      return [pressed, p.host.sent(...LOOKS).at(-1)];
    };
    const is = (i, type, down, to) => {
      assert.equal(i.type, type);
      assert.equal(type === "scroll" ? i.down : i.side, down);
      assert.ok(Math.abs(i.to - to) < 1.5, JSON.stringify(i) + " for " + to);
    };
    // The thumb stays under the pointer where it is held; a press beside it brings its middle there.
    let [pressed, last] = await drag([250, 675], [350, 640]);
    is(pressed[0], "scroll", false, 220);
    is(last, "scroll", false, 320);
    [pressed, last] = await drag([825, 500], [825, 560]);
    is(pressed[0], "scroll", true, 450);
    is(last, "scroll", true, 510);
    // Nothing for the other buttons.
    assert.equal((await drag([250, 675], [350, 675], "right"))[1], undefined);
    // A border goes with the pointer, and is kept when it is let go.
    [pressed, last] = await drag([400, 160], [400, 210]);
    assert.deepEqual(pressed, []);
    is(last, "border", false, 216);
    assert.equal(last.done, true);
    assert.ok(p.host.sent("border").slice(0, -1).every((i) => !i.done));
    [, last] = await drag([844, 400], [700, 400]);
    is(last, "border", true, 704);
    await p.move(844, 400);
    assert.equal(await p.cursor(), "ew-resize");
    await p.move(400, 162);
    assert.equal(await p.cursor(), "ns-resize");
    p.host.posts.length = 0;
    const [x, y] = [400, 162];
    await p.page.mouse.dblclick(x, y);
    await p.rest();
    assert.deepEqual(p.host.sent("border"), [{ type: "border", side: false, to: null, done: true }]);
    await p.move(400, 400);
    assert.notEqual(await p.cursor(), "ns-resize");
    // The line below the small map is one as well.
    p.host.divide = DIVIDE;
    await p.page.evaluate(() => refresh());
    await p.rest();
    [pressed, last] = await drag([950, 149], [950, 199]);
    assert.deepEqual(pressed, []);
    is(last, "divide", undefined, 195);
    assert.equal(last.done, true);
    await p.move(950, 149);
    assert.equal(await p.cursor(), "ns-resize");
    p.host.posts.length = 0;
    await p.page.mouse.dblclick(950, 149);
    await p.rest();
    assert.deepEqual(p.host.sent("divide"), [{ type: "divide", to: null, done: true }]);
    await p.move(400, 400);
    // With Alt the wheel moves the map up and down.
    await p.page.keyboard.down("Alt");
    await p.page.mouse.wheel(0, 100);
    await p.page.keyboard.up("Alt");
    await p.rest();
    near(p.host.moved, [0, -100], "up and down");
    await p.close();
  },
  async "the left edge of the plan of the day is dragged, kept and put back"(browser) {
    // Between the map and the list.
    const p = await open(browser, { listEdge: [MAP[0] + MAP[2] + 12, 200, 9, 400], late: 20 });
    const x = MAP[0] + MAP[2] + 15;
    await p.move(x, 300);
    assert.equal(await p.cursor(), "ew-resize");
    await p.down();
    await p.move(x - 40, 320);
    await p.move(x - 90, 330);
    await p.up();
    await p.rest();
    assert.deepEqual(p.host.orders(), [], "no click");
    const sent = p.host.sent("list_edge"), last = sent.at(-1);
    assert.ok(Math.abs(last.to - (MAP[0] + MAP[2] + 18 - 90)) < 1.5 && last.done, JSON.stringify(last));
    assert.ok(sent.slice(0, -1).every((i) => !i.done));
    p.host.posts.length = 0;
    await p.page.mouse.dblclick(x, 300);
    await p.rest();
    assert.deepEqual(p.host.sent("list_edge"), [{ type: "list_edge", to: null, done: true }]);
    await p.close();
  },
  async "the small map lies on whole pixels of the screen, and its ground is asked for once"(browser) {
    // Sizes at which a pixel of the stage is no whole number of the window's.
    for (const viewport of [{ width: 1366, height: 1024 }, { width: 1501, height: 1126 }]) {
      const dots = viewport.height / 768, at = (v) => Math.round(v) / dots;
      const mark = (x, y, w, h, color, blink) => ({ kind: "dot", x: at(x), y: at(y), w: at(w), h: at(h), color, blink });
      const name = "overview-ground-1";
      const more = [
        { kind: "piece", x: at(20), y: at(10), w: at(12), h: at(6), sprite: name, from: [0, 0, 4, 2] },
        // The world's seam: its last column, then its first.
        { kind: "piece", x: at(40), y: at(10), w: at(3), h: at(6), sprite: name, from: [3, 0, 1, 2] },
        { kind: "piece", x: at(43), y: at(10), w: at(3), h: at(6), sprite: name, from: [0, 0, 1, 2] },
        mark(60, 10, 3, 3, "#ffff00", false),
        mark(70, 10, 3, 3, "#ffff00", true),
      ];
      const p = await open(browser, { more }, viewport);
      const inks = (x, y, w) => p.page.evaluate(([x, y, w]) => {
        const all = [...ctx.getImageData(x, y, w, 1).data];
        return Array.from({ length: w }, (_, i) => all.slice(4 * i, 4 * i + 3).join());
      }, [x, y, w]);
      const row = INKS.map((i) => i.slice(0, 3).join()).flatMap((i) => [i, i, i]);
      assert.deepEqual(await inks(20, 10, 12), row);
      assert.deepEqual(await inks(20, 12, 12), row);
      assert.deepEqual(await inks(20, 13, 12), [...row].reverse());
      assert.deepEqual(await inks(40, 10, 6), [...row.slice(9), ...row.slice(0, 3)]);
      const yellow = (n) => Array(n).fill("255,255,0");
      assert.deepEqual((await inks(59, 11, 5)).slice(1, 4), yellow(3));
      const edge = await inks(59, 11, 5);
      assert.ok(edge[0] !== "255,255,0" && edge[4] !== "255,255,0", edge.join(" "));
      // The unit in hand comes and goes, the city beside it stays.
      const seen = new Set();
      for (let i = 0; i < 12; i++) {
        seen.add((await inks(71, 11, 1))[0]);
        assert.deepEqual(await inks(61, 11, 1), yellow(1));
        await pause(100);
      }
      assert.equal(seen.size, 2);
      await p.page.evaluate(() => refresh());
      await p.rest();
      assert.deepEqual(p.host.asked, [name]);
      // Another ground takes its place, and the old one is not kept.
      p.host.more = more.map((d) => (d.sprite ? { ...d, sprite: "overview-ground-2" } : d));
      await p.page.evaluate(() => refresh());
      await p.rest();
      assert.deepEqual(p.host.asked, [name, "overview-ground-2"]);
      assert.deepEqual(await p.page.evaluate(() => [...sprites.keys()]), ["overview-ground-2"]);
      // The host has been told how many pixels there are.
      assert.equal(await p.page.evaluate(() => pixelsSent), viewport.height);
      await p.close();
    }
  },
  async "a press on a battle only skips it, and what it came to goes along with the map"(browser) {
    const p = await open(browser, { late: 20 });
    const mark = (color, x, y) => ({ kind: "rect", x: x - 10, y: y - 10, w: 20, h: 20, color });
    // The scene has the map elsewhere; the plate afterwards is the red mark of these cases.
    const begin = async (serial, ms, holds = true) => {
      p.host.posts.length = 0;
      const [mx, my] = p.host.moved;
      p.host.play = {
        serial, clip: MAP, moved: [mx, my], stops: [ms], holds, boxed: false,
        scenes: [{ draws: [mark("#ffff00", 300, 300)], pictures: [{ ms, draws: [mark("#ff0000", 120, 400)] }] }],
        after: [{ ms: 4000, draws: [mark("#ff0000", DOT[0] + mx, DOT[1] + my)] }],
      };
      p.host.revision++;
      await p.page.evaluate(() => refresh());
    };
    let serial = 1;
    for (const button of ["left", "right", "middle"]) {
      for (const [from, to] of [[[100, 600], [300, 500]], [UNIT, [400, 460]], [[100, 600], [101, 600]]]) {
        await begin(serial++, 20000);
        near(await p.dot(), [120, 400], "the battle");
        await p.move(...from);
        await p.down(button);
        await p.move(...to);
        await p.up(button);
        await p.rest();
        assert.deepEqual(p.host.orders(), [], button + " is no order");
        assert.deepEqual(p.host.sent("pan"), [], button + " does not drag");
        near(await p.dot(), [DOT[0] + p.host.moved[0], DOT[1] + p.host.moved[1]], "skipped");
        // Its keys and clicks are still the battle's for a moment.
        await pause(350);
      }
    }
    // Afterwards the map is dragged as ever, and the plate with it.
    await p.move(100, 600);
    await p.down();
    await p.move(190, 560);
    near(await p.dot(), [590, 260], "both marks together");
    await p.up();
    await p.rest();
    near(await p.dot(), [590, 260], "and at rest");
    // The wheel waits for the battle.
    await begin(serial++, 20000);
    await p.move(200, 400);
    await p.page.mouse.wheel(0, -120);
    await p.rest();
    assert.equal(p.host.zoom, 1);
    // The step of one's own unit does not hold the hand up.
    await begin(serial++, 20000, false);
    await p.move(100, 600);
    await p.down();
    await p.move(130, 600);
    near(await p.dot(), [620, 260], "at once");
    await p.up();
    await p.rest();
    assert.deepEqual(p.host.orders(), []);
    await p.close();
  },
  async "a right click acts only on the screen that was seen, and the window's size is told"(browser) {
    const p = await open(browser, {}, { width: 1500, height: 900 });
    await p.move(100, 600);
    await p.down("right");
    p.host.picture = "Another";
    p.host.revision++;
    await p.page.evaluate(() => refresh());
    await p.up("right");
    await p.rest();
    assert.deepEqual(p.host.orders(), []);
    assert.match(await p.says(), /screen changed/);
    p.host.posts.length = 0;
    await p.page.setViewportSize({ width: 1920, height: 1080 });
    await p.rest();
    const { width, tall } = p.host.sent("display").at(-1);
    assert.equal(width, 1365);
    assert.ok(Math.abs(tall - 1080) < 1, String(tall));
    await p.close();
  },
  async "a click and a key right after a drag are not lost"(browser) {
    const p = await open(browser, { late: 120 });
    const drag = async () => {
      await p.move(100, 600);
      await p.down();
      await p.move(200, 600);
      await p.up();
    };
    await drag();
    await p.down();
    await p.up();
    await p.rest();
    assert.deepEqual(p.host.orders(), [{ type: "click", ...point(p.host.orders()[0], 200, 600) }]);
    assert.equal(await p.says(), "");
    await drag();
    await p.page.keyboard.press("g");
    await p.rest();
    assert.deepEqual(p.host.orders().map((i) => i.type), ["click", "key"]);
    // But not on another screen than the one it was meant for.
    await drag();
    await p.down();
    p.host.picture = "Another";
    p.host.revision++;
    await p.up();
    await p.rest();
    assert.equal(p.host.orders().length, 2);
    assert.match(await p.says(), /screen changed/);
    await p.close();
  },
  async "a watched game goes on under the hand"(browser) {
    const p = await open(browser, { watching: true });
    await p.move(100, 600);
    await p.down();
    for (let i = 1; i <= 50; i++) {
      await p.move(100 + 4 * i, 600 - i);
      await pause(8);
    }
    near(await p.dot(), [700, 250], "under the hand");
    await p.up();
    await p.rest();
    near(p.host.moved, [200, -50], "the host");
    assert.ok(p.host.sent("tick").length > 10, "it goes on");
    assert.deepEqual(p.host.orders(), []);
    await p.close();
  },
  async "a drag ends beyond the window, with the focus, and when a city opens"(browser) {
    const p = await open(browser);
    await p.move(100, 300);
    await p.down("right");
    await p.move(150, 300);
    await p.page.evaluate(() => dispatchEvent(new MouseEvent("mousemove", { clientX: -80, clientY: 300, buttons: 2 })));
    near(await p.dot(), [320, 300], "outside");
    await p.page.evaluate(() => dispatchEvent(new MouseEvent("mouseup", { button: 2, clientX: -80, clientY: 300 })));
    await p.up("right");
    await p.rest();
    near(p.host.moved, [-180, 0], "let go outside");
    await p.move(100, 300);
    await p.down();
    await p.move(150, 300);
    await p.page.evaluate(() => dispatchEvent(new Event("blur")));
    await p.move(300, 300);
    await p.up();
    await p.rest();
    near(p.host.moved, [-130, 0], "without the focus");
    assert.equal(p.host.sent("pan").at(-1).held, false);
    await p.move(100, 300);
    await p.down();
    await p.move(150, 300);
    await p.rest();
    p.host.map = false;
    p.host.revision++;
    await p.page.evaluate(() => refresh());
    p.host.posts.length = 0;
    await p.move(300, 300);
    await p.up();
    await p.rest();
    assert.deepEqual(p.host.posts.map((i) => i.input.type), []);
    assert.equal(await p.page.evaluate(() => look), null);
    await p.close();
  },
};
// The place as sent, if it is the wanted one.
function point(input, x, y) {
  near([input.x, input.y], [x, y], "the click");
  return { x: input.x, y: input.y };
}

(async () => {
  const browser = await chromium.launch();
  const wanted = process.argv[2] || "";
  let failed = 0;
  for (const [name, run] of Object.entries(cases).filter(([name]) => name.includes(wanted))) {
    try {
      await run(browser);
      console.log("PASS " + name);
    } catch (e) {
      failed++;
      console.log("FAIL " + name + "\n" + e.stack);
    }
  }
  await browser.close();
  process.exit(failed ? 1 : 0);
})();
