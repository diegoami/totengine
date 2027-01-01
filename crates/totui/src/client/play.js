"use strict";
const canvas = document.querySelector("#game"),
  ctx = canvas.getContext("2d"),
  stage = document.querySelector("#stage"),
  entry = document.querySelector("#entry"),
  error = document.querySelector("#error");
const token = document.querySelector("meta[name=totengine-token]").content;
let frame = null,
  scale = 1,
  busy = false,
  editPending = false,
  pendingKey = null,
  pendingFocus = null,
  pendingFocusEpoch = null,
  focusEpoch = 0,
  focusAwaiting = null,
  pendingFocusClick = null,
  pendingDoubleClick = null,
  inFlight = null,
  lastClick = null,
  assets = "",
  sprites = new Map(),
  counter = 0,
  paintedRevision = -1;
const prefix = crypto.getRandomValues(new Uint32Array(1))[0] >>> 0;
function id() {
  return prefix * 1048576 + ++counter;
} // below Number.MAX_SAFE_INTEGER
// Declared before the first resize() below: drawCanvas() reads it, and a
// `let` used before its declaration throws and stops the whole script (#298).
let paintedFrame = null, paintedImages = new Map();
// Map-tooltip pointer state (#284); declared before any paint, like the above.
let hover = null, hoverTimer = null;
// The map in the hand (hand.rs): `press` a button that may begin a drag, `look` a movement on its way to the host. Its
// `x` and `y` are where the hand wants the map, counted as the frame's `hand.moved` counts, so that the difference is
// what the picture lacks, whatever answers come in between.
let press = null, look = null, zooming = null, lookSerial = 0, noClick = false, afterLook = null;
let mapLayer = null, lookFrame = 0;
// Logical stage width (#321): 768 high, as wide as the window allows from
// 1024 (4:3) to 1792 (21:9). The core draws for the width it was told;
// `stageW` is the width of the frame on screen.
let stageW = 1024, pendingDisplay = false, displaySent = false;
function wantedWidth() {
  return Math.min(1792, Math.max(1024, Math.floor(innerWidth * 768 / Math.max(1, innerHeight))));
}
// Reported on load, on resize and on full-screen changes only, never in
// answer to a frame: two tabs of different sizes must not take turns
// overriding each other. The last one resized wins; the other letterboxes.
function sendDisplay() {
  if (!frame) return;
  if (busy) pendingDisplay = true;
  else {
    // How high the stage will be: a larger window shows more land.
    const width = wantedWidth(), tall = 768 * Math.min(innerWidth / width, innerHeight / 768);
    send({ type: "display", width, fullscreen: !!document.fullscreenElement, tall });
  }
}
function resize() {
  stageW = paintedFrame?.width || 1024;
  scale = Math.min(innerWidth / stageW, innerHeight / 768);
  for (const el of [stage, canvas]) el.style.width = stageW + "px";
  const dpr = window.devicePixelRatio || 1;
  // On whole device pixels, or the browser blurs everything a little.
  const edge = (room) => Math.round(room / 2 * dpr) / dpr;
  stage.style.transform = `translate(${edge(innerWidth - stageW * scale)}px,${edge(innerHeight - 768 * scale)}px) scale(${scale})`;
  // Native-resolution backing store (#281): the element stays stageW x 768 CSS px
  // and the stage transform scales it, so on-screen device pixels are
  // stageW*scale*dpr wide — exactly the backing store below. Text renders
  // vector-crisp through the draw transform; sprites stay nearest-neighbour.
  canvas.width = Math.round(stageW * scale * dpr);
  canvas.height = Math.round(768 * scale * dpr);
  canvas.style.width = canvas.width / scale / dpr + "px";
  canvas.style.height = canvas.height / scale / dpr + "px";
  drawCanvas();
}
addEventListener("resize", () => {
  resize();
  sendDisplay();
});
// Leaving full screen with the browser's own keys reports the real state.
document.addEventListener("fullscreenchange", sendDisplay);
resize();
// An error that the next successful paint clears.
let transientError = false;
// The host has restarted since this page loaded: its token is refused, so
// only a reload can help and no later message replaces that one (#291).
let staleHost = false;
function showError(s, transient = false) {
  if (staleHost) return;
  transientError = transient;
  error.textContent = s;
  error.style.display = s ? "block" : "none";
}
// The pictures of a tile that lie on each other, 64 x 32 without half-transparent pixels: ground, woods, river, fields,
// roads. A map has several to a tile, and one drawn picture costs what the next does, so they are drawn as one.
const TILE_PICTURE = /^(terrain|overlay|river|mouth|road|rail|irrigation|farmland|mine|pollution|special|shield|village|dark)(-|$)/;
// So many of them are kept beyond those on the screen.
const TOGETHER_KEPT = 4096;
function together(draws) {
  const out = [];
  let last = null;
  for (const d of draws) {
    if (d.kind !== "sprite" || d.w !== 2 * d.h || !TILE_PICTURE.test(d.sprite)) {
      last = null;
      out.push(d);
    } else if (last && last.x === d.x && last.y === d.y && last.w === d.w && last.h === d.h) {
      last.sprite += "+" + d.sprite;
    } else {
      last = { ...d };
      out.push(last);
    }
  }
  return out;
}
// A failed sprite stays cached this long, so however often frames arrive
// the host is asked again at most this often (#499).
const SPRITE_RETRY_MS = 1500;
// Pictures one over the other, each at its place on the tile; those that the sheets lack are left out.
async function onto(layers) {
  const parts = await Promise.all(layers.map(([name]) => name && sprite(name)));
  const c = document.createElement("canvas");
  c.width = 64;
  c.height = 32;
  const g = c.getContext("2d");
  parts.forEach((part, i) => part && !part.missing && g.drawImage(part, layers[i][1], layers[i][2]));
  return c;
}
async function sprite(key) {
  if (sprites.has(key)) return sprites.get(key);
  const promise = (async () => {
    // What stands on one tile ([`together`]), or a ground with its neighbours' edges, `terrain-2-1~3...s`
    // (`Atlas::picture`): put together here, once, and drawn as one picture.
    const layers = key.split("+"), [ground, corners] = key.split("~");
    if (layers.length > 1) return onto(layers.map((layer) => [layer, 0, 0]));
    if (corners !== undefined)
      return onto([[ground, 0, 0], ...corners.split(".").map((kind, k) =>
        [kind && `edge-${kind}-${k}`, k < 2 ? 32 : 0, k === 1 || k === 2 ? 16 : 0])]);
    let r = await fetch(`/sprite/${assets}/${key}`);
    if (!r.ok) throw Error("Artwork unavailable: " + key);
    if (r.status === 204) {
      console.warn("These sheets have no picture " + key);
      const none = document.createElement("canvas");
      none.missing = true;
      return none;
    }
    const buffer = await r.arrayBuffer(),
      v = new DataView(buffer),
      w = v.getUint32(0, true),
      h = v.getUint32(4, true);
    if (w * h * 4 + 8 !== buffer.byteLength) throw Error("Invalid sprite");
    const c = document.createElement("canvas");
    c.width = w;
    c.height = h;
    c.getContext("2d").putImageData(
      new ImageData(new Uint8ClampedArray(buffer, 8), w, h),
      0,
      0,
    );
    return c;
  })();
  sprites.set(key, promise);
  // Drop a failure afterwards; the next poll's paint then retries it.
  promise.catch((e) => {
    e.artwork = true;
    setTimeout(() => {
      if (sprites.get(key) === promise) sprites.delete(key);
    }, SPRITE_RETRY_MS);
  });
  return promise;
}
const FACE = '"Times New Roman","Liberation Serif",Tinos,"DejaVu Serif",Georgia,serif';
// How much smaller a wide face is drawn so that words keep to their places, as
// `face_scale` of the desktop client does.
let faceScaled = 0;
function faceScale(ctx) {
  if (!faceScaled) {
    const words = "The West Romans take Mogontiacum from the Francs 0123456789";
    ctx.font = `100px ${FACE}`;
    const letter = ctx.measureText(words).width / 100 / words.length;
    faceScaled = Math.min(1, Math.max(0.75, 0.5 / letter));
  }
  return faceScaled;
}
// A line of several colours, each part after the one before it; narrower where the face is wider than its room.
function drawWords(ctx, d) {
  const size = d.size * faceScale(ctx);
  ctx.font = `${size}px ${FACE}`;
  ctx.textBaseline = "top";
  const widths = d.parts.map((p) => ctx.measureText(p.text).width);
  const wide = widths.reduce((a, b) => a + b, 0);
  ctx.save();
  ctx.translate(d.x, d.y + (d.size - size) / 2);
  if (wide > d.w) ctx.scale(d.w / wide, 1);
  ctx.lineJoin = "round";
  ctx.lineWidth = 3;
  ctx.strokeStyle = "#000000c0";
  // The edges first: none may lie on its neighbour's letters.
  for (const edge of d.edge ? [true, false] : [false]) {
    let x = 0;
    d.parts.forEach((p, i) => {
      ctx.fillStyle = p.color;
      if (edge) ctx.strokeText(p.text, x, 0);
      else {
        ctx.fillText(p.text, x, 0);
        if (p.bold) ctx.fillText(p.text, x + 0.6, 0);
      }
      x += widths[i];
    });
  }
  ctx.restore();
}
// A battle or a step that goes on by itself (`client/battles.rs`): since when, as if it had begun with its first picture.
let play = null, playBegun = 0, playOver = 0, playTimer = null, playSkipped = -1e9, playLent = 0;
// What happened stays longer under the pointer, so much at most (`LINGER` of the core).
const PLAY_LINGER_MS = 8000, PLAY_LOOK_MS = 100;
const lengthOf = (pictures) => pictures.reduce((all, p) => all + p.ms, 0);
function scenesLength(p) {
  return p.scenes.reduce((all, s) => all + lengthOf(s.pictures), 0);
}
// Milliseconds since its beginning, or null when none goes on.
function playGone() {
  return play ? performance.now() - playBegun : null;
}
// The picture that is due, what lies under it, and how long it stays.
function playShows() {
  let ms = playGone();
  if (ms === null) return null;
  for (const { draws, pictures } of [...play.scenes, { draws: null, pictures: play.after }])
    for (const p of pictures) {
      if (ms < p.ms) return { under: draws, over: p.draws, left: p.ms - ms, held: p.held };
      ms -= p.ms;
    }
  return null;
}
function takePlay(next) {
  // Each is played once, however often its frame comes; one that another page began goes on from where it is.
  if (!next.play || next.play.serial === playOver) play = null;
  else if (play?.serial === next.play.serial) play = next.play;
  else {
    play = next.play;
    playBegun = performance.now() - (next.gone || 0);
    playLent = 0;
  }
  playOn();
}
function playOn() {
  clearTimeout(playTimer);
  playTimer = null;
  if (!play) return;
  let now = playShows();
  if (now) {
    const [x, y, w, h] = now.held || [0, 0, 0, 0];
    const [dx, dy] = playShift(), hx = hover?.x - dx, hy = hover?.y - dy;
    const rests = hover && hx >= x && hx < x + w && hy >= y && hy < y + h;
    // Shortly before its end, and only as long as the pointer is there.
    if (rests && now.left <= PLAY_LOOK_MS && playLent < PLAY_LINGER_MS) {
      playBegun += PLAY_LOOK_MS;
      playLent += PLAY_LOOK_MS;
      now = playShows();
    }
    const early = now.held && now.left > PLAY_LOOK_MS ? PLAY_LOOK_MS - 10 : 0;
    playTimer = setTimeout(playOn, Math.max(4, now.left - early));
    drawCanvas();
  } else endPlay();
}
function endPlay() {
  if (!play) return;
  clearTimeout(playTimer);
  playOver = play.serial;
  play = playTimer = null;
  drawCanvas();
  resumeOpponents();
}
// How long the scenes still last; the opponents' next move waits for them.
function playLeft() {
  return play ? Math.max(0, scenesLength(play) - playGone()) : 0;
}
// What a key does, or a click (null), while the scenes go on, as `Play::press`: true where it is spent on that.
function playPress(key) {
  const skips = [null, "Escape", "Enter", " "].includes(key), ms = playGone();
  if (skips && performance.now() - playSkipped < PLAY_GRACE_MS) return true;
  if (ms === null || ms >= scenesLength(play)) return false;
  if (play.boxed || (play.holds && skips)) {
    playSkipped = performance.now();
    const next = play.stops.find((stop) => stop > ms);
    if (next === undefined) endPlay();
    else {
      playBegun = performance.now() - next;
      playOn();
      if (!playLeft()) rearmOpponents();
    }
    return true;
  }
  endPlay();
  return false;
}
// So long after a skip its keys are still those of a person who means the battle.
const PLAY_GRACE_MS = 300;
function drawCanvas() {
  if (!paintedFrame) return;
  // Draw in logical stageW x 768 coordinates; the transform maps them onto the
  // native-resolution backing store set in resize() (#281).
  const dpr = window.devicePixelRatio || 1;
  ctx.setTransform(scale * dpr, 0, 0, scale * dpr, 0, 0);
  ctx.clearRect(0, 0, stageW, 768);
  ctx.imageSmoothingEnabled = false;
  const shows = playShows(), tip = look || shows?.under ? null : hoverTip();
  // Neither a tip nor a brightened button lies on a battle.
  const lit = litShown = look || shows?.under ? null : litUnder();
  // A battle's scene has the map where it was then, wherever the hand has it now.
  drawAll(shows?.under || paintedFrame.draws.concat(lit?.draws || [], tip ? tipDraws(tip) : []), shows?.under ? [0, 0] : lookOffset());
  if (!shows) return;
  ctx.save();
  ctx.beginPath();
  ctx.rect(...play.clip);
  ctx.clip();
  if (!shows.under) ctx.translate(...playShift());
  drawAll(shows.over);
  ctx.restore();
}
// What a battle has come to goes along with its square while the map is dragged.
function playShift() {
  const moved = paintedFrame?.hand?.moved, from = play?.moved;
  if (!moved || !from) return [0, 0];
  const [dx, dy] = lookOffset();
  return [moved[0] + dx - from[0], moved[1] + dy - from[1]];
}
function drawAll(draws, [dx, dy] = [0, 0]) {
  let skip = false;
  for (const d of draws) {
    if (d.kind === "map_end") {
      if (!skip) ctx.restore();
      skip = false;
    } else if (skip) {
      continue;
    } else if (d.kind === "map") {
      if (dx || dy) {
        skip = true;
        drawMoved(d, dx, dy);
        continue;
      }
      ctx.save();
      ctx.beginPath();
      ctx.rect(d.x, d.y, d.w, d.h);
      ctx.clip();
    } else drawOne(ctx, d);
  }
}
// So much more than the map's window the host draws while the map is held (`REACH` in hand.rs).
const HAND_REACH = 192;
// The map as it was painted last, moved by the hand since then: one picture, not its thousands.
function drawMoved(map, dx, dy) {
  const dots = scale * (window.devicePixelRatio || 1);
  const { x, y, w, h } = { x: map.x - HAND_REACH, y: map.y - HAND_REACH, w: map.w + 2 * HAND_REACH, h: map.h + 2 * HAND_REACH };
  if (mapLayer?.of !== paintedFrame || mapLayer.dots !== dots) {
    const picture = mapLayer?.picture || document.createElement("canvas");
    // A canvas of the same size is only emptied, which is cheaper than another.
    picture.width = Math.ceil(w * dots);
    picture.height = Math.ceil(h * dots);
    const g = picture.getContext("2d");
    g.setTransform(dots, 0, 0, dots, -x * dots, -y * dots);
    g.imageSmoothingEnabled = false;
    const { draws } = paintedFrame, from = draws.indexOf(map);
    for (let i = from + 1; i < draws.length && draws[i].kind !== "map_end"; i++) drawOne(g, draws[i], true);
    mapLayer = { of: paintedFrame, dots, picture };
  }
  ctx.save();
  ctx.beginPath();
  // A round world that fits whole turns in its place: what leaves at one side comes in at the other.
  const whole = paintedFrame.hand?.whole;
  ctx.rect(whole ? whole[0] : map.x, map.y, whole ? whole[1] : map.w, map.h);
  ctx.clip();
  // On whole device pixels, or every picture blurs.
  const near = (v) => Math.round(v * dots) / dots;
  for (const turn of whole ? [-whole[1], 0, whole[1]] : [0])
    ctx.drawImage(mapLayer.picture, near(x + dx + turn), near(y + dy), mapLayer.picture.width / dots, mapLayer.picture.height / dots);
  ctx.restore();
}
function drawOne(ctx, d, still = false) {
    switch (d.kind) {
      case "rect":
        ctx.fillStyle = d.color;
        ctx.fillRect(d.x, d.y, d.w, d.h);
        break;
      case "text":
        ctx.fillStyle = d.color;
        // Same serif face family as the desktop client, matching the
        // original's serif treatment (decision 0009, #439); the desktop client
        // loads a serif TTF for the same reason.
        ctx.font = `${d.size * faceScale(ctx)}px ${FACE}`;
        ctx.textBaseline = "top";
        ctx.fillText(d.text, d.x, d.y + (d.size * (1 - faceScale(ctx))) / 2);
        break;
      case "words": drawWords(ctx, d); break;
      case "tile":
        ctx.save();ctx.translate(d.x,d.y);ctx.fillStyle=ctx.createPattern(paintedImages.get(d.sprite),"repeat");ctx.fillRect(0,0,d.w,d.h);ctx.restore();break;
      case "unit_sprite":
        if (d.blink && !still && Math.floor(performance.now()/500)%2) break;
        ctx.drawImage(paintedImages.get(d.sprite), d.x, d.y, d.w, d.h);
        break;
      case "sprite":
        // A scenario's title picture is a painting, not a sheet of small ones.
        ctx.imageSmoothingEnabled = d.sprite.startsWith("title-");
        ctx.imageSmoothingQuality = "high";
        ctx.drawImage(paintedImages.get(d.sprite), d.x, d.y, d.w, d.h);
        ctx.imageSmoothingEnabled = false;
        break;
      case "piece":
      case "dot": {
        // On whole device pixels, whatever the window's size.
        if (d.blink && !still && Math.floor(performance.now()/500)%2) break;
        const dots = scale * (window.devicePixelRatio || 1), near = (v) => Math.round(v * dots) / dots;
        const x = near(d.x), y = near(d.y), w = near(d.x + d.w) - x, h = near(d.y + d.h) - y;
        if (d.kind === "dot") {
          ctx.fillStyle = d.color;
          ctx.fillRect(x, y, w, h);
        } else if (!paintedImages.get(d.sprite)?.missing) ctx.drawImage(paintedImages.get(d.sprite), ...d.from, x, y, w, h);
        break;
      }
      case "cursor":
        if (d.blink && !still && Math.floor(performance.now()/500)%2) break;
        ctx.strokeStyle = d.color; ctx.lineWidth = 1;
        ctx.beginPath();ctx.moveTo(d.x-d.w/2,d.y);ctx.lineTo(d.x,d.y-d.h/2);
        ctx.lineTo(d.x+d.w/2,d.y);ctx.lineTo(d.x,d.y+d.h/2);ctx.closePath();ctx.stroke();
        break;
      case "line":
        ctx.strokeStyle = d.color;
        ctx.lineWidth = d.width;
        ctx.beginPath();
        ctx.moveTo(d.x, d.y);
        ctx.lineTo(d.x2, d.y2);
        ctx.stroke();
        break;
    }
}
// Map tooltips (#284, opt-in under Settings): the frame carries each tip's
// hit area and draws; one shows after the pointer rests 450 ms (the desktop
// client's TIP_DELAY_MS). Any click, key or wheel restarts the wait. While the
// selected unit is dragged to where it shall go, its way is there at once.
function hoverTip() {
  if (!hover || !hover.rested || !document.hasFocus()) return null;
  for (const t of paintedFrame.tips || []) {
    const inside = t.diamond
      ? Math.abs(hover.x - t.x) / t.hw + Math.abs(hover.y - t.y) / t.hh <= 1
      : hover.x >= t.x && hover.x < t.x + 2 * t.hw && hover.y >= t.y && hover.y < t.y + 2 * t.hh;
    // A key's words go again (`TIP_STAYS_MS`).
    if (inside) return t.brief && performance.now() - hover.since > 4000 ? null : t;
  }
  return null;
}
// What brightens at once under the pointer: a button of the start screen.
let litShown = null;
function litUnder() {
  if (!hover || !document.hasFocus()) return null;
  return (paintedFrame?.lit || []).find((t) => hover.x >= t.x && hover.x < t.x + 2 * t.hw &&
    hover.y >= t.y && hover.y < t.y + 2 * t.hh) || null;
}
// A shown tip's route markers (path preview) walk back along each step's
// parent, as the desktop client's tip_draws does, then the tip's own draws.
function tipDraws(tip) {
  const route = paintedFrame.route || [], out = [];
  let at = tip.route;
  for (let n = 0; n < route.length && at != null && route[at]; n++) {
    out.push(...route[at].draws);
    at = route[at].parent;
  }
  return out.concat(tip.draws);
}
function restartHover() {
  clearTimeout(hoverTimer);
  const shown = hover?.rested;
  if (hover) hover.rested = false;
  if (shown) drawCanvas();
  if (hover && paintedFrame?.tips?.length)
    hoverTimer = setTimeout(() => {
      if (!hover) return;
      hover.rested = true;
      hover.since = performance.now();
      drawCanvas();
      hoverTimer = setTimeout(drawCanvas, 4050);
    }, dragPress?.unit ? 0 : 450);
}
canvas.addEventListener("mousemove", (e) => {
  const r = canvas.getBoundingClientRect();
  const x = (e.clientX - r.left) / scale, y = (e.clientY - r.top) / scale;
  if (hover && hover.x === x && hover.y === y) return;
  hover = { x, y, rested: false };
  if (litUnder() !== litShown) drawCanvas();
  restartHover();
});
canvas.addEventListener("mouseleave", () => { hover = null; restartHover(); drawCanvas(); });
// A left press becomes the map drag on release with Shift held at the press
// or after a 400 ms hold, never as a double click's second press (#623;
// the client's map_drag_press, the original's 0x40deb9 timer).
const MAP_DRAG_HOLD_MS = 400;
let dragPress = null;
canvas.addEventListener("mousedown", (e) => {
  // The middle button scrolls pages of its own accord.
  if (e.button === 1) e.preventDefault();
  restartHover();
  // While one button holds the map, another does nothing.
  noClick = !!press?.going;
  if (noClick) return;
  const seen = frame && (!loading() || sameScene(frame, paintedFrame)) ? paintedFrame : null;
  dragPress = e.button === 0
    ? { shift: e.shiftKey, at: performance.now(), seen, text: shownText(), first: e.detail <= 1, look: lookSerial }
    : null;
  // On a battle a press only skips that: no click on the map and no drag.
  const battle = !!play?.holds && playLeft() > 0;
  if (battle) {
    press = null;
    if (dragPress) dragPress.battle = true;
    else playPress(null);
    return;
  }
  const [x, y] = place(e), hand = paintedFrame?.hand;
  const grip = e.button <= 2 && grips(hand, x, y);
  // With the left button a drag from the selected unit is the original's Go To.
  if (dragPress) Object.assign(dragPress, { x, y, unit: grip === "unit" });
  // Neither the map nor the unit: what is sent is where the pointer is, not how far it went.
  const part = ["overview", "across", "down", "band", "side", "list", "divide"].includes(grip) || grip?.track ? grip : null;
  if (part && part !== "overview" && e.button) return void (press = null);
  press = grip && (e.button || grip !== "unit")
    ? { button: e.button, x, y, disc: part, going: false, seen, text: shownText(), look: lookSerial } : null;
  if (!press || !part || part === "overview") return;
  if (part === "band" || part === "side" || part === "list" || part === "divide") {
    const i = part === "side" || part === "list" ? 1 : 0;
    press.off = part === "list" ? x - hand.list_edge[0] - 6 : part === "divide" ? y - hand.divide[1]
      : [y, x][i] - hand.borders[i][1 - i] - 8;
    // A double click gives the bar its usual size back.
    noClick = true;
    if (e.detail === 2) {
      press = null;
      look = { x: 0, y: 0, held: false, disc: part, at: borderAt(part, null, true) };
      tellLook();
    }
    return;
  }
  // A slider of ours, or the bar of a list: to where it is pressed, and along.
  if (part.track) {
    noClick = true;
    takeHold(x, y);
    return;
  }
  // A scroll bar goes to where it is pressed at once; its thumb stays where it is held.
  const i = part === "down" ? 1 : 0, bar = hand.bars[i], along = [x, y][i], track = bar.place[2 + i];
  let off = along - bar.from;
  if (bar.round) off = ((off % track) + track) % track;
  press.off = off >= 0 && off < bar.long ? off : bar.long / 2;
  takeHold(x, y);
});
// The map or the overview in the hand. The page moves the picture by itself and tells the host the new place at this rate.
const HAND_SLOP = 5, LOOK_MS = 60;
function place(e) {
  const r = canvas.getBoundingClientRect();
  return [(e.clientX - r.left) / scale, (e.clientY - r.top) / scale];
}
// A border is there now: that of the top bar, of the side bar, the left edge of the plan of the day, or the line below the
// small map.
function borderAt(part, to, done) {
  if (part === "divide") return { type: "divide", to, done };
  return part === "list" ? { type: "list_edge", to, done } : { type: "border", side: part === "side", to, done };
}
// What a button takes hold of there, as `Hand::at` says it.
function grips(hand, x, y) {
  const within = ([ax, ay, w, h]) => x >= ax && x < ax + w && y >= ay && y < ay + h;
  const slide = hand?.slides?.find((s) => within(s.place));
  if (slide) return slide;
  if (!hand || hand.over.some(within)) return null;
  if (hand.overview && within(hand.overview)) return "overview";
  if (hand.divide && within(hand.divide)) return "divide";
  for (const [i, name] of [[0, "across"], [1, "down"]]) if (hand.bars?.[i] && within(hand.bars[i].place)) return name;
  for (const [i, name] of [[0, "band"], [1, "side"]]) if (hand.borders?.[i] && within(hand.borders[i])) return name;
  if (hand.list_edge && within(hand.list_edge)) return "list";
  if (!within(hand.map)) return null;
  const tile = ([cx, cy, w, h]) => Math.abs(x - cx) / w + Math.abs(y - cy) / h <= 1;
  return hand.unit.some(within) || hand.tile.some(tile) ? "unit" : "map";
}
// How far the painted map is from where the hand wants it: never past the end of the world.
function lookOffset() {
  const hand = paintedFrame?.hand;
  if (!look || look.disc || !hand) return [0, 0];
  const keep = (v, room) => (room ? Math.min(room[1], Math.max(room[0], v)) : v);
  return [keep(look.x - hand.moved[0], hand.across), keep(look.y - hand.moved[1], hand.down)];
}
function redrawLook() {
  lookFrame ||= requestAnimationFrame(() => { lookFrame = 0; drawCanvas(); });
}
// Takes the map up where the picture shows it, also while an earlier movement is still on its way.
function takeUp(disc = false) {
  const [dx, dy] = lookOffset(), [mx, my] = paintedFrame.hand.moved;
  look = { x: mx + dx, y: my + dy, held: true, disc, at: null };
}
// Nothing was done between these two frames but looking elsewhere.
function sameScene(a, b) {
  return !!a?.hand && a.hand.scene === b?.hand?.scene;
}
// The press has become a drag.
function takeHold(x, y) {
  // One's own unit is where it goes: its way is not waited for.
  if (play && !play.holds && playLeft() > 0) endPlay();
  press.going = noClick = true;
  dragPress = null;
  takeUp(press.disc);
  press.from = [look.x - press.x, look.y - press.y];
  if (!press.disc || press.disc === "overview") document.body.classList.add("holding");
  followHand(x, y);
}
function followHand(x, y) {
  if (!look) return;
  ++lookSerial;
  const { disc, off } = press;
  if (disc?.track) {
    const [sx, sy, w, h] = disc.place, part = w > h ? (x - sx - disc.spare) / (w - 2 * disc.spare) : (y - sy - disc.spare) / (h - 2 * disc.spare);
    look.at = { type: "slide", track: disc.track, part: Math.min(1, Math.max(0, part)) };
  } else if (disc === "overview") look.at = { type: "overview", x, y };
  else if (disc === "across" || disc === "down") look.at = { type: "scroll", down: disc === "down", to: (disc === "down" ? y : x) - off };
  else if (disc) look.at = borderAt(disc, (disc === "side" || disc === "list" ? x : y) - off, false);
  else {
    look.x = press.from[0] + x;
    look.y = press.from[1] + y;
    redrawLook();
  }
  if (disc) look.wanted = look.at;
  tellLook();
}
// Over a border the pointer says that it can be moved.
canvas.addEventListener("mousemove", (e) => {
  if (press?.going) return;
  const grip = grips(paintedFrame?.hand, ...place(e));
  canvas.style.cursor = { band: "ns-resize", side: "ew-resize", list: "ew-resize", divide: "ns-resize" }[grip] || "";
});
addEventListener("mousemove", (e) => {
  if (!press) return;
  // Released where the page did not hear of it.
  if (!(e.buttons & [1, 4, 2][press.button])) return letGo();
  const [x, y] = place(e);
  if (!press.going) {
    if (Math.hypot(x - press.x, y - press.y) <= HAND_SLOP) return;
    if (!paintedFrame?.hand) return void (press = null);
    return takeHold(x, y);
  }
  followHand(x, y);
});
function letGo() {
  const going = press?.going;
  press = null;
  document.body.classList.remove("holding");
  if (!going || !look) return;
  look.held = false;
  // A size is kept when its border is let go.
  if (["border", "list_edge", "divide"].includes(look.wanted?.type)) look.at = { ...look.wanted, done: true };
  tellLook();
}
addEventListener("mouseup", (e) => {
  if (!press || e.button !== press.button) return;
  const { going, disc, x, y } = press, still = press;
  letGo();
  // The other two buttons, without a drag: they ask about the square and centre it.
  if (going || disc || !e.button) return;
  if (!samePicture(still)) return showError("The screen changed during the click; try again", true);
  send({ type: e.button === 1 ? "middle_click" : "right_click", x, y });
});
// The screen is still the one on which the button was pressed. That of a watched game never stands still, and no click
// there can change the game.
function samePicture(press) {
  return frame?.watching || press.seen && press.text === shownText() &&
    (press.look === lookSerial && sameScene(press.seen, paintedFrame) || picture(press.seen) === picture(paintedFrame));
}
addEventListener("blur", letGo);
canvas.addEventListener("contextmenu", (e) => e.preventDefault());
canvas.addEventListener("auxclick", (e) => e.preventDefault());
let lookTimer = null, lookSent = 0;
const LOOKS = ["pan", "zoom", "overview", "scroll", "border", "list_edge", "divide", "slide"];
// Sends what the hand has done since the last time, one input at a time; called again after every answer.
function tellLook() {
  if ((!look && !zooming) || busy || staleHost || !frame) return;
  // The frame that has just come is not painted yet: what it lacks is not known.
  if (loading()) return;
  if (!paintedFrame.hand) {
    // A box or a city has opened: the host lets go by itself.
    look = zooming = null;
    return;
  }
  const wait = lookSent + LOOK_MS - performance.now();
  if (wait > 0 && (!look || look.held)) {
    lookTimer ||= setTimeout(() => { lookTimer = null; tellLook(); }, wait);
    return;
  }
  let input = null;
  if (look?.disc) {
    if (look.at) input = look.at;
    look.at = null;
    if (!look.held) look = null;
  } else if (look?.held) {
    const [dx, dy] = lookOffset();
    if (Math.hypot(dx, dy) >= 1) input = { type: "pan", dx, dy, held: true };
  } else if (look?.last) {
    look = null;
    redrawLook();
  } else if (look) {
    // What is left, and the host lets go.
    const [dx, dy] = lookOffset();
    look.last = true;
    input = { type: "pan", dx, dy, held: false };
  }
  if (!input && zooming) {
    input = zooming;
    zooming = null;
  }
  if (!input) return;
  lookSent = performance.now();
  send(input);
}
addEventListener("keydown", restartHover, true);
canvas.addEventListener("wheel", restartHover, { passive: true });
// Animation only redraws the canvas. No input, network, DOM editing or game tick.
setInterval(() => {
  if (paintedFrame?.draws.some(d => d.blink)) drawCanvas();
}, 100);
let paintSerial = 0, pixelsSent = 0, selectAll = false;
// Sound (#322). Browsers let a page be heard after its first key or click only.
let audio = null, loudness = null, heard = null, soundsOf = "", playing = 0;
const soundBuffers = new Map(), SOUNDS_AT_ONCE = 5;
// The volume, and after it what keeps several loud sounds at once from breaking up: a compressor, and a curve that bends
// what still gets through, up to five times the full loudness, to below 1.
function soundWay(audio) {
  const gain = audio.createGain(), press = audio.createDynamicsCompressor();
  const fifth = audio.createGain(), curve = audio.createWaveShaper();
  Object.assign(press.threshold, { value: -9 });
  Object.assign(press.knee, { value: 6 });
  Object.assign(press.ratio, { value: 12 });
  Object.assign(press.attack, { value: 0.002 });
  Object.assign(press.release, { value: 0.2 });
  // Such a compressor makes everything louder by about a half; that is taken back here.
  fifth.gain.value = 0.65 / SOUNDS_AT_ONCE;
  const points = new Float32Array(4097);
  for (let i = 0; i < points.length; i++) {
    const x = (i / 2048 - 1) * SOUNDS_AT_ONCE, over = Math.abs(x) - 0.7;
    points[i] = over <= 0 ? x : Math.sign(x) * (0.7 + 0.25 * Math.tanh(over / 0.25));
  }
  curve.curve = points;
  // The music comes in here, behind the volume of the sounds.
  gain.press = press;
  gain.connect(press).connect(fifth).connect(curve).connect(audio.destination);
  return gain;
}
function wakeSound() {
  document.querySelector("#hint").textContent = "";
  if (!audio) {
    try {
      audio = new AudioContext();
      loudness = soundWay(audio);
      musicLoudness = audio.createGain();
      musicLoudness.connect(loudness.press);
    } catch {
      audio = null;
      return;
    }
  }
  if (audio.state === "suspended") audio.resume().catch(() => {});
}
for (const gesture of ["pointerdown", "keydown"]) addEventListener(gesture, wakeSound, true);
function soundBuffer(name) {
  let buffer = soundBuffers.get(name);
  if (!buffer) {
    buffer = (async () => {
      const r = await fetch(`/sound/${soundsOf}/${encodeURIComponent(name)}`);
      if (r.status !== 200) return null;
      const data = await r.arrayBuffer(), head = new DataView(data);
      const rate = head.getUint32(0, true), channels = head.getUint32(4, true);
      const samples = new Int16Array(data, 8), length = Math.floor(samples.length / channels);
      const made = audio.createBuffer(channels, length, rate);
      for (let c = 0; c < channels; c++) {
        const out = made.getChannelData(c);
        for (let i = 0; i < length; i++) out[i] = samples[i * channels + c] / 32768;
      }
      return made;
    })().catch(() => null);
    soundBuffers.set(name, buffer);
  }
  return buffer;
}
async function playSound(cue) {
  const asked = performance.now();
  const buffer = await soundBuffer(cue.name);
  const late = performance.now() - asked;
  // What comes much too late belongs to nothing on the screen any more.
  if (!buffer || late > 2000 || playing >= SOUNDS_AT_ONCE) return;
  const source = audio.createBufferSource();
  source.buffer = buffer;
  source.connect(loudness);
  source.onended = () => playing--;
  playing++;
  source.start(audio.currentTime + Math.max(0, (cue.after || 0) - late) / 1000);
}
// One that goes on and on while the frame names it: the drums of an audience, after its fanfare.
let drums = null;
async function beatDrums(cue) {
  if ((cue?.serial ?? null) === (drums?.serial ?? null)) return;
  drums?.source?.stop();
  const mine = (drums = cue ? { serial: cue.serial, source: null } : null);
  if (!mine) return;
  const buffer = await soundBuffer(cue.name);
  if (!buffer || drums !== mine) return;
  mine.source = audio.createBufferSource();
  mine.source.buffer = buffer;
  mine.source.loop = true;
  mine.source.connect(loudness);
  mine.source.start(audio.currentTime + (cue.after || 0) / 1000);
}
// The piece of music that the frame names. It is fetched whole: the host serves one request at a time, and a page that
// takes its time over a file would hold the game up.
let musicLoudness = null, piece = null;
async function playMusic(next) {
  const wanted = next.music_volume ? next.music : null;
  musicLoudness.gain.value = ((next.music_volume || 0) / 10) ** 2;
  if ((wanted?.serial ?? null) === (piece?.serial ?? null)) return;
  if (piece?.element) {
    piece.element.pause();
    URL.revokeObjectURL(piece.element.src);
  }
  const mine = (piece = wanted ? { serial: wanted.serial, element: null } : null);
  if (!mine) return;
  const over = (failed) => {
    if (piece === mine) tellMusic({ type: "music_over", serial: mine.serial, failed });
  };
  try {
    const r = await fetch(`/music/${next.assets}/${encodeURIComponent(wanted.name)}`);
    if (r.status !== 200) throw Error("no such piece");
    const data = await r.blob();
    if (piece !== mine) return;
    mine.element = new Audio(URL.createObjectURL(data));
    mine.element.onended = () => over(false);
    audio.createMediaElementSource(mine.element).connect(musicLoudness);
    await mine.element.play();
  } catch (e) {
    // It was stopped, or another began.
    if (piece === mine && e.name !== "AbortError") over(true);
  }
}
function tellMusic(input) {
  if (staleHost || frame?.music?.serial !== input.serial) return;
  if (busy) setTimeout(() => tellMusic(input), 100);
  else send(input);
}
// Every sound has a number: a page plays those above the last it knows, and none of those before it was opened.
function hear(next) {
  const last = (next.sounds || []).reduce((n, cue) => Math.max(n, cue.serial), 0);
  const fresh = heard === null ? [] : (next.sounds || []).filter((cue) => cue.serial > heard);
  heard = Math.max(heard ?? 0, last);
  if (soundsOf !== next.assets) {
    soundsOf = next.assets;
    soundBuffers.clear();
  }
  const volume = next.volume || 0;
  if (audio) {
    beatDrums(volume ? next.drums : null);
    playMusic(next);
  }
  if (loudness) loudness.gain.value = (volume / 10) ** 2;
  if ((!fresh.length || !volume) && !(next.music && next.music_volume && !audio)) return;
  if (!audio) {
    // No fault, so not where errors stand.
    document.querySelector("#hint").textContent = "🔇 Sound begins with your first key or click";
    return;
  }
  for (const cue of fresh) playSound(cue);
}
async function paint(next) {
  if (frame && next.revision < frame.revision) return;
  frame = next;
  // Whatever becomes of the sound, the picture is painted.
  try {
    hear(next);
  } catch (e) {
    console.warn("sound", e);
  }
  document.body.classList.toggle("film", !!next.film);
  document.body.classList.toggle("alone", !!next.alone);
  // The page around the picture has the scheme's colours; without them its own, which are the dark one's.
  const own = document.documentElement.style;
  for (const name of [...own]) if (name.startsWith("--") && !next.page?.[name]) own.removeProperty(name);
  for (const [name, color] of Object.entries(next.page || {})) own.setProperty(name, color);
  if (assets !== next.assets) {
    assets = next.assets;
    sprites.clear();
  }
  const serial = ++paintSerial;
  next = { ...next, draws: together(next.draws) };
  let all = next.draws;
  if (next.play && next.play.serial !== playOver) {
    const scenes = next.play.scenes.map((s) => ({ ...s, draws: together(s.draws) }));
    next.play = { ...next.play, scenes };
    all = all.concat(...scenes.flatMap((s) => [s.draws, ...s.pictures.map((p) => p.draws)]));
  }
  const keys = [
    ...new Set(
      all.filter((d) => d.kind === "sprite" || d.kind === "unit_sprite" || d.kind === "tile" || d.kind === "piece").map((d) => d.sprite),
    ),
  ];
  const images = await Promise.all(keys.map(sprite));
  const ready = new Map(keys.map((k, i) => [k, images[i]]));
  if (sprites.size > TOGETHER_KEPT + ready.size)
    for (const k of sprites.keys()) if (/[+~]/.test(k) && !ready.has(k)) sprites.delete(k);
  if (serial !== paintSerial) return;
  // Large, and of one box alone; or the world as it was known before.
  for (const k of sprites.keys()) if (/^(title-|overview-ground-)/.test(k) && !ready.has(k)) sprites.delete(k);
  paintedFrame = next;
  paintedImages = ready;
  takePlay(next);
  if (next.width !== stageW) resize();
  else drawCanvas();
  // Full screen follows the player's choice (#321). A refused request (no
  // recent user gesture) reports the real state back.
  if (next.fullscreen && !document.fullscreenElement)
    document.documentElement.requestFullscreen().catch(sendDisplay);
  else if (!next.fullscreen && document.fullscreenElement)
    document.exitFullscreen().catch(() => {});
  if (!displaySent) {
    displaySent = true;
    setTimeout(sendDisplay, 0);
  }
  const meta = next.entry;
  if (meta) {
    // A poll started before the edit can still return the pre-edit revision.
    const awaitingEdit = inFlight?.input.type === "edit" && inFlight.revision === next.revision;
    if (entry.dataset.field !== meta.id) {
      entry.value = meta.value;
      entry.dataset.field = meta.id;
      editPending = false;
      selectAll = !!meta.all;
    } else if (!editPending && !awaitingEdit) entry.value = meta.value;
    Object.assign(entry.style, {
      left: meta.x + "px",
      top: meta.y + "px",
      width: meta.w + "px",
      height: meta.h + "px",
    });
    entry.hidden = false;
    if (document.activeElement !== entry) entry.focus({ preventScroll: true });
    // A proposal gives way to the first letter typed.
    if (selectAll) entry.select();
    selectAll = false;
  } else {
    editPending = false;
    entry.hidden = true;
    entry.dataset.field = "";
    if (document.activeElement === entry) canvas.focus();
  }
  paintedRevision = next.revision;
  if (transientError) showError("");
  tellLook();
}
async function refresh() {
  const r = await fetch("/state");
  if (!r.ok) throw Error("Host unavailable");
  await paint(await r.json());
  // Reconnect (including a new tab) can finish an already authorized opponent
  // round after lost POST responses. GET itself remains read-only; continuation
  // uses bounded, revision-checked tick POSTs, never another End Turn.
  resumeOpponents();
}
let opponentTimer = null;
function rearmOpponents() {
  clearTimeout(opponentTimer);
  opponentTimer = null;
  resumeOpponents();
}
// Others move, or a program that plays with the person has something to do.
function goesOn() {
  return frame?.phase === "Opponents" && frame.advancing || !!frame?.ticks;
}
function resumeOpponents() {
  if (staleHost || opponentTimer !== null || !goesOn()) return;
  opponentTimer = setTimeout(() => {
    opponentTimer = null;
    // The active request's finally block will rearm this if it is still busy.
    // A battle that is still being painted is not over.
    if ((loading() && frame.play && frame.play.serial !== playOver) || playLeft() > 0) return void resumeOpponents();
    if (!busy && goesOn()) send({ type: "tick" });
  }, Math.max(20, frame.wait || 0, playLeft()));
}
// A watched game ticks all the time: a key or click pressed meanwhile waits for the answer.
// Nothing in such a game changes by it, so the picture it was meant for does not matter.
let pendingWatch = null;
function sendPendingWatch() {
  if (!pendingWatch || busy || !frame) return;
  if (loading()) return void setTimeout(sendPendingWatch, 10);
  const { input, seen } = pendingWatch;
  pendingWatch = null;
  // In a person's own game a click is for the picture it was made on; a program that plays on is stopped by any.
  if (frame.watching || input.type === "key" || frame.plays_on || picture(seen) === picture(paintedFrame)) send(input);
}
// The newest frame is not on screen yet: the player still sees an older one
// (or nothing), so nothing they do may act on the newer one (#498).
function loading() {
  return !paintedFrame || paintedFrame.revision !== frame.revision;
}
// What the player sees of a frame. The revision also rises for focus and
// display inputs that change nothing, so it cannot say whether the screen did.
function picture(f) {
  return JSON.stringify([f.width, f.draws, f.entry]);
}
// The same without the text field's value, which the frame also draws: while
// the player types, the page shows newer text than the frame does.
function pictureAroundText(f) {
  const t = f.entry;
  if (!t) return picture(f);
  const echo = (d) => d.kind === "text" && d.text === t.value &&
    d.x >= t.x && d.x < t.x + t.w && d.y >= t.y && d.y < t.y + t.h;
  return JSON.stringify([f.width, f.draws.filter((d) => !echo(d)), { ...t, value: "" }]);
}
// The open field shows text the host does not hold.
function textUnsent() {
  return !entry.hidden && entry.value !== paintedFrame?.entry?.value;
}
function shownText() {
  return entry.hidden ? null : entry.value;
}
// Keys on the start screen are typed into its search: they wait for one another in their order, and for no picture.
// What comes after the search has been left is for a screen nobody has seen, and is dropped.
let typedKeys = [], wakePaint = null;
function sendTyped() {
  if (busy || !typedKeys.length) return;
  if (!frame?.typing) typedKeys = [];
  else send(typedKeys.shift(), id(), null, true);
}
// What a player does to the screen that is seen.
const ACTS = ["key", "click", "right_click", "middle_click", "drag", "double_click"];
// Inputs that do not depend on what is on screen.
const UNSEEN_OK = ["focus", "display", "tick", "pixels", "music_over", "pan", "zoom", "overview", "scroll", "border", "list_edge", "divide", "slide"];
async function send(input, requestId = id(), focusRequest = null, typed = false) {
  // Nothing this page sends is accepted any more (#291).
  if (!frame || staleHost) return;
  if (frame.typing && input.type === "key" && !typed) {
    pendingDoubleClick = lastClick = null;
    typedKeys.push(input);
    wakePaint?.();
    return sendTyped();
  }
  const ticking = frame.ticks && (loading() || inFlight?.input.type === "tick");
  if ((frame.watching || (ticking || frame.plays_on) && entry.hidden) &&
      ["key", "click", "right_click", "middle_click", "wheel"].includes(input.type) && (loading() || busy)) {
    pendingWatch = { input, seen: paintedFrame };
    if (!busy) setTimeout(sendPendingWatch, 10);
    return;
  }
  // Locally rejected input is still newer intent. It must cancel an older
  // queued gesture even though it cannot safely act on the pending selection.
  if (!["double_click", "tick", "music_over"].includes(input.type)) {
    pendingDoubleClick = null;
    if (input.type !== "click") lastClick = null;
  }
  // So does a newer key or click for a queued key.
  if (ACTS.includes(input.type)) pendingKey = null;
  if ([...ACTS, "edit", "wheel"].includes(input.type)) pendingFocusClick = null;
  // While the map moves on its way to the host, a key or click for the same screen waits for it.
  if (ACTS.includes(input.type)) {
    afterLook = null;
    if (busy && LOOKS.includes(inFlight?.input.type) && sameScene(frame, paintedFrame)) {
      afterLook = { input, requestId, seen: paintedFrame, text: shownText(), look: lookSerial };
      return;
    }
  }
  // The second press of a double click belongs to the click in flight; the
  // host checks that gesture against the screen of the first press.
  const secondPress = input.type === "double_click" && busy && inFlight?.id === input.first_click;
  if (!UNSEEN_OK.includes(input.type) && !typed && !secondPress && loading()) {
    if (input.type === "edit") {
      // Never replayed: put the field back to what the painted screen holds.
      editPending = false;
      entry.value = paintedFrame?.entry?.value ?? "";
    }
    if (input.type !== "wheel") showError("The screen is still loading; wait for it, then try again", true);
    return;
  }
  // The press that focuses the window can finish before the host acknowledges
  // focus. Remember its painted picture and send it only after that acknowledgement.
  if (input.type === "click" && focusAwaiting !== null && (!busy || inFlight?.input.type === "focus")) {
    pendingFocusClick = { input, requestId, seen: picture(paintedFrame), text: shownText() };
    return;
  }
  if (busy) {
    if (input.type === "focus") {
      pendingFocus = input.focused;
      pendingFocusEpoch = focusRequest;
    }
    else if (input.type === "double_click" && inFlight?.id === input.first_click && inFlight.input.type === "click")
      // Keep the first second-click attempt, even if invalid. A third event
      // cannot repair its coordinates before shared validation consumes it.
      pendingDoubleClick ??= input;
    else if (input.type === "edit") editPending = true;
    else if (input.type === "key" && !entry.hidden)
      pendingKey = { input, seen: pictureAroundText(paintedFrame), value: entry.value };
    // Wheel notches only scroll lists; dropping one while busy is harmless.
    else if (input.type === "wheel") return;
    // Re-sent once the request in flight finishes.
    else if (input.type === "display") { pendingDisplay = true; return; }
    else if (input.type === "pixels") { pixelsSent = 0; return; }
    else if (input.type !== "tick") showError("Input is pending; wait for the refreshed selection");
    return;
  }
  // A key or click may confirm the open field, so it is refused unless the
  // host holds the text on show (#752). Only a failed request leaves such text.
  if (ACTS.includes(input.type) && textUnsent()) {
    showError("The text has not reached the game yet; wait for the refreshed screen", true);
    return;
  }
  busy = true;
  // Screen input carries the revision the player saw.
  const seen = typed || UNSEEN_OK.includes(input.type) ? frame : paintedFrame || frame;
  const request = { revision: seen.revision, id: requestId, input };
  inFlight = request;
  let receivedFrame = false;
  let focusAccepted = false;
  try {
    let r; // A network retry keeps the identical ID, revision and payload.
    for (let n = 0; n < 2; n++) {
      try {
        r = await fetch("/input", {
          method: "POST",
          headers: {
            "Content-Type": "application/json",
            "X-Totengine-Token": token,
          },
          body: JSON.stringify(request),
        });
        break;
      } catch (e) {
        if (n === 1) throw e;
      }
    }
    const data = await r.json();
    if (!r.ok) {
      if (r.status === 403 && data.error === "Origin or launch token differs") {
        showError("The game server restarted: reload this page (F5) to keep playing.");
        staleHost = true;
      } else showError(data.error || "Input rejected");
      await refresh();
      receivedFrame = true;
    } else {
      showError("");
      // The next letter does not wait for the pictures of this one.
      const next = new Promise((resolve) => { wakePaint = resolve; });
      const painting = paint(data);
      if (data.typing && typedKeys.length) painting.catch(() => {});
      else await Promise.race([painting, next]);
      wakePaint = null;
      receivedFrame = true;
      focusAccepted = focusRequest !== null;
    }
  } catch (e) {
    showError(e.message + " — reconnect to retrieve the pending decision", e.artwork);
  } finally {
    busy = false;
    inFlight = null;
    let focusClick = null;
    if (focusRequest !== null && focusRequest === focusAwaiting) {
      focusAwaiting = null;
      focusClick = pendingFocusClick;
      pendingFocusClick = null;
    }
    if (pendingDoubleClick && frame.city_click !== pendingDoubleClick.first_click)
      pendingDoubleClick = null;
    if (pendingFocus !== null) {
      const focused = pendingFocus;
      const epoch = pendingFocusEpoch;
      pendingFocus = null;
      pendingFocusEpoch = null;
      // Begin immediately: a newer focus event must not be overtaken by an
      // older transition waiting in a timer callback.
      send({ type: "focus", focused }, id(), epoch);
    } else if (pendingDoubleClick) {
      const pending = pendingDoubleClick;
      pendingDoubleClick = null;
      if (frame.city_click === pending.first_click) send(pending);
    } else if (editPending && !entry.hidden) {
      // Begin immediately here too: a key pressed before a delayed edit would
      // confirm the shorter text the host still has.
      editPending = false;
      send({ type: "edit", field: entry.dataset.field, value: entry.value });
    } else if (pendingKey) {
      // The key was meant for the dialog, focus and text the player saw (#752).
      const { input: key, seen, value } = pendingKey;
      pendingKey = null;
      if (!loading() && !entry.hidden && entry.value === value && pictureAroundText(paintedFrame) === seen)
        send(key);
      else showError("The screen changed before the key was sent; try again", true);
    } else if (focusClick && focusAccepted) {
      if (!loading() && shownText() === focusClick.text && picture(paintedFrame) === focusClick.seen) {
        lastClick = focusClick.requestId;
        send(focusClick.input, focusClick.requestId);
      } else showError("The screen changed before the click was sent; try again", true);
    } else sendPendingWatch();
    sendTyped();
    tellLook();
    if (afterLook && !busy && !(look && !look.held)) {
      const { input: next, requestId, seen, text, look: then } = afterLook;
      afterLook = null;
      if (!loading() && sameScene(seen, paintedFrame) && text === shownText() && then === lookSerial) {
        if (next.type === "click") lastClick = requestId;
        send(next, requestId);
      } else showError("The screen changed before the click was sent; try again", true);
    }
    if (pendingDisplay) {
      pendingDisplay = false;
      setTimeout(sendDisplay, 0);
    }
    // A watched game and the small map draw on whole device pixels, so the host must know them.
    if (frame?.draws && (frame.watching || frame.draws.some((d) => d.kind === "piece")) && pixelsSent !== canvas.height) {
      pixelsSent = canvas.height;
      setTimeout(() => send({ type: "pixels", height: canvas.height }), 0);
    }
    // Every acknowledged response can be the last request before opponents
    // need another tick, including a queued double click or focus transition.
    if (receivedFrame) resumeOpponents();
  }
}
canvas.addEventListener("click", (e) => {
  // The end of a drag that moved the map.
  if (noClick) return void (noClick = false);
  const r = canvas.getBoundingClientRect();
  const x = (e.clientX - r.left) / scale, y = (e.clientY - r.top) / scale;
  const press = dragPress;
  dragPress = null;
  // Pressed or released during a battle it only skips that.
  if (playPress(null) || press?.battle) return;
  // The host checks a double click against the screen of its first press.
  // Every other click must have been pressed on the picture it is released
  // on, a second press whose gesture is no longer valid included (#749).
  const double = e.detail > 1 && lastClick && (frame.city_click === lastClick || inFlight?.id === lastClick);
  // While a program plays on the picture never stands still, and a click is for that alone.
  if (!double && press && !samePicture(press) && !(frame?.plays_on && press.seen?.plays_on)) {
    showError("The screen changed during the click; try again", true);
    return;
  }
  // A drag is never a click on the map. From the selected unit it is the Go To, however quick; from anything beside the
  // map to it, nothing.
  const dragged = press && Math.hypot(x - press.x, y - press.y) > HAND_SLOP;
  const onMap = ["map", "unit"].includes(grips(paintedFrame?.hand, x, y));
  if (dragged && press.unit) return onMap ? void send({type:"drag", x, y}) : undefined;
  if (dragged && onMap) return;
  if (press?.first && (press.shift || performance.now() - press.at >= MAP_DRAG_HOLD_MS)) {
    send({type:"drag", x, y});
  } else if (double) {
    send({type:"double_click", x, y, first_click:lastClick});
  } else {
    lastClick = id();
    send({type:"click", x, y}, lastClick);
  }
});
// The wheel scrolls lists one page per notch (#284). Touchpads send many
// small pixel deltas, so those accumulate to one notch first.
// Over the map it zooms where the pointer is; with Shift, or turned to the side, it moves the map.
let wheelAccum = 0, wheelRest = null;
canvas.addEventListener("wheel", (e) => {
  e.preventDefault();
  const [x, y] = place(e), hand = paintedFrame?.hand;
  if (play?.holds && playLeft() > 0) return;
  const onMap = hand?.wheel && ["map", "unit"].includes(grips(hand, x, y));
  // With Alt it moves the map up and down.
  if (onMap && e.altKey) return wheelPan(0, (e.deltaY || e.deltaX) * [1, 32, 400][e.deltaMode] / scale);
  if (onMap && (e.shiftKey || Math.abs(e.deltaX) > Math.abs(e.deltaY))) {
    const dots = [1, 32, 400][e.deltaMode] / scale;
    // Some browsers turn a wheel with Shift to the side by themselves.
    return wheelPan(...(e.deltaX ? [e.deltaX * dots, e.deltaY * dots] : [e.deltaY * dots, 0]));
  }
  // Two fingers drawn apart come as a wheel with Ctrl, in small parts.
  wheelAccum += (e.deltaMode === 0 ? e.deltaY : Math.sign(e.deltaY) * 100) * (onMap && e.ctrlKey ? 5 : 1);
  if (Math.abs(wheelAccum) < 50) return;
  const delta = Math.sign(wheelAccum);
  wheelAccum = 0;
  if (!onMap) return void send({type:"wheel", x, y, delta});
  ++lookSerial;
  zooming = { type: "zoom", x, y, by: (zooming?.by || 0) - delta };
  if (!zooming.by) zooming = null;
  tellLook();
}, { passive: false });
function wheelPan(ax, ay) {
  if (!look?.held || look.disc) takeUp();
  look.x -= ax;
  look.y -= ay;
  if (press?.going && press.from) press.from = [press.from[0] - ax, press.from[1] - ay];
  else {
    // A wheel has no place to come back to: at the end of the world it stands still.
    const [dx, dy] = lookOffset(), { moved } = paintedFrame.hand;
    Object.assign(look, { x: moved[0] + dx, y: moved[1] + dy });
  }
  ++lookSerial;
  redrawLook();
  tellLook();
  clearTimeout(wheelRest);
  wheelRest = setTimeout(() => {
    if (press?.going || !look?.held) return;
    look.held = false;
    tellLook();
  }, 150);
}
entry.addEventListener("input", () => {
  editPending = true;
  if (!busy || loading()) {
    editPending = false;
    send({ type: "edit", field: entry.dataset.field, value: entry.value });
  }
});
addEventListener("keydown", (e) => {
  // Every key is the browser's again, F5 above all: only a reload helps (#750).
  if (staleHost) return;
  if (!e.repeat && e.altKey && e.key === "Enter") {
    e.preventDefault();
    send({ type: "key", key: "Alt+Enter" });
    return;
  }
  if (e.repeat || e.altKey) return;
  const editing = document.activeElement === entry;
  if (editing && !["Enter", "Escape", "Tab"].includes(e.key)) return;
  const modified = e.ctrlKey || e.metaKey;
  let key = e.key === "Tab" && e.shiftKey ? "ShiftTab" :
    e.key.length === 1 ? e.key.toLowerCase() : e.key;
  // Physical keypad position works with Num Lock either on or off. Do not
  // translate these while a text field owns input or a modifier is held.
  if (!editing && !modified && /^Numpad[0-9]$/.test(e.code)) key = e.code.slice(6);
  // The digits above the letters have a name of their own: a scenario's scripts tell them from the keypad's.
  else if (!editing && !modified && !e.shiftKey && /^Digit[0-9]$/.test(e.code)) key = e.code;
  if (modified) {
    if (editing || !["s", "l", "n", "z", "x", "g", "r", "o"].includes(key) || e.shiftKey) return;
    // Retire is Ctrl+R; Command+R stays the browser's reload.
    if (key === "r" && !e.ctrlKey) return;
    key = "Ctrl+" + key;
  } else if (e.shiftKey && ["z", "x", "t", "r", "d", "p", "c"].includes(key)) key = "Shift+" + key;
  else if (e.shiftKey && /^[a-z]$/.test(key)) {
    // Nothing of the game's own, but a scenario's scripts may listen to it.
    if (editing) return;
    key = "Shift+" + key;
  }
  // "?" (Shift+/ on most layouts) opens the keyboard help (#284).
  if (["Enter", "Escape", "Tab", "ShiftTab", "ArrowLeft", "ArrowRight",
       "ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End", " ", "+", "-", "=",
       "Ctrl+s", "Ctrl+l", "Ctrl+n", "Ctrl+z", "Ctrl+x", "Ctrl+g", "Ctrl+r", "Ctrl+o", "Shift+z", "Shift+x",
       "Shift+t", "Shift+c", "Shift+r", "Shift+d", "Shift+p", "Shift+s",
       "Backspace", "Delete", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12"].includes(key) ||
      (!editing && /^[abvcwzxfghiknprmeostl123456789?.]$/.test(key)) ||
      // For a scenario's scripts, which may listen to any key.
      (!editing && /^([djquy0]|Digit[0-9]|Shift\+[a-z])$/.test(key))) {
    e.preventDefault();
    if (!playPress(key)) send({ type: "key", key });
  }
});
addEventListener("blur", () => {
  ++focusEpoch;
  focusAwaiting = null;
  pendingFocusClick = null;
  send({ type: "focus", focused: false });
});
addEventListener("focus", async () => {
  const epoch = ++focusEpoch;
  focusAwaiting = epoch;
  pendingFocusClick = null;
  try {
    await refresh();
    // A later blur (or focus) owns the state even if this refresh finishes last.
    if (epoch === focusEpoch) send({ type: "focus", focused: true }, id(), epoch);
  } catch (e) {
    if (epoch === focusEpoch) {
      focusAwaiting = null;
      pendingFocusClick = null;
      showError(e.message, e.artwork);
    }
  }
});
setInterval(() => {
  if (frame?.phase !== "Closed" && !busy && !editPending)
    refresh().catch((e) => showError(e.message, e.artwork));
}, 1500);
refresh().catch((e) => showError(e.message, e.artwork));
