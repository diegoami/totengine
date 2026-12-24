// The new-game boxes in a real browser against a running client (#567): a name typed and
// confirmed before the host has answered must reach the game, and a second fast Enter must not
// skip the city-style box. Requests are held back so that both races happen every time.
//
// Start `totplay --no-open --port=8773` first (with TOTENGINE_SAVES set to a scratch folder), then:
//   node tools/new_game_browser.cjs
// The install is read from CIVTOT_HOME; without it the client's open demo is used.
const { chromium } = require("playwright");

const origin = process.env.TOTENGINE_CLIENT_ORIGIN || "http://127.0.0.1:8773";

(async () => {
  const browser = await chromium.launch({
    args: ["--no-sandbox"],
    executablePath: process.env.TOTENGINE_BROWSER_EXECUTABLE,
  });
  const page = await browser.newPage({ viewport: { width: 1024, height: 768 } });
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto(origin);

  const idle = () => page.waitForFunction(() =>
    typeof frame !== "undefined" && frame && !busy && !pendingKey && !editPending &&
    paintedRevision === frame.revision);
  const texts = async () => { await idle(); return page.evaluate(() => frame.draws.filter((d) => d.kind === "text").map((d) => d.text)); };
  const has = async (needle) => (await texts()).some((t) => t.includes(needle));
  const click = async (label) => {
    await idle();
    const at = await page.evaluate((label) => frame.draws.find((d) => d.kind === "text" && d.text.includes(label)), label);
    if (!at) throw Error("missing " + label);
    await page.mouse.click(at.x + 8, at.y + 6);
    await idle();
  };
  const key = async (k) => { await idle(); await page.keyboard.press(k); await idle(); };
  const expect = (ok, what) => { if (!ok) throw Error(what); };

  await click("New game");
  for (let i = 0; i < 9 && !(await has("Name:")); i++) await key("Enter");
  expect(await has("Name:"), "the name box never came");

  await page.route("**/input", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, 300));
    await route.continue();
  });
  // Typed and confirmed at once: the edit is still in flight, the Enter waits for it.
  await page.locator("#entry").fill("Zenobia");
  await page.keyboard.press("Enter");
  // A second Enter was meant for the box on screen: it must not accept the next one.
  await page.keyboard.press("Enter");
  await idle();
  await page.waitForTimeout(700);
  await idle();
  await page.unroute("**/input");
  expect(await has("Start game [Enter]"), "not on the city-style box");
  expect(!(await has("Turn")) && !(await has("Choose research")), "the second Enter started the game");

  await key("Enter");
  expect(await has("Zenobia of the"), "the typed name did not reach the game");
  expect(errors.length === 0, errors.join("; "));
  console.log("new-game boxes: a fast Enter reached the game once, with the typed name");
  await browser.close();
})().catch((e) => { console.error(e.message); process.exit(1); });
