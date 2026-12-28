# Plan: an audience that the person asks for (line 8 of `docs/screens.md`)

A plan, nothing built. In the original one opens the Foreign Minister (F3), chooses a civ and sends an emissary. Then one says what one wants. Here one only answers their emissaries, and may offer peace.

## What the original has (static, `civ2.bak`)

| Part | Bytes | What it does |
|---|---|---|
| Menu `0x450115` (`DIPLOMACYMENU`) | 780 | nine lines, shown by the treaty: done; alliance; peace; a gift from an ally; tribute; withdraw your troops; cancel the alliance; a proposal; a gift |
| Answers `0x44b755` | 10,340 | how the civ takes the first eight: 27 boxes, among them `PEACENOPATIENCE`, `ALLIANCENOBETRAY`, `GIVEMORE`, `PERHAPSTHROWIN`, `FEEBLE`, `CANCELALLY` |
| Proposals `0x44dfb9` (`FAVORMENU`) | 5,032 | exchange of knowledge; war against an enemy, for a price; exchange of maps |
| Gifts `0x44f361` (`GIFTMENU`) | 3,508 | an advance, gold, a unit; what the civ thinks of it |

What they call is mostly in the engine and proven against the program: the situation `0x44729b`, the exchange of advances `0x449748`, broken treaties `0x44af04`, prices, moods, the Senate `0x448c78`. New are only the four above, about 19,700 bytes of code.

## Steps

1. **The answers as a plain function** beside `native_ai/parley/whole.rs`, with the same callback for questions. Proof as for the talks before: some thousand contexts through the unpatched program (`tools/whole_talks_check.py` extended), the whole image compared, 100 of 100 equal before anything is shown to a person.
   Order: peace, tribute, withdrawal, cancel; then alliance; then gifts; then exchange and war for a price; maps last.
2. **The order.** A new command "audience with civ N", and the answers as `emissary` has them now. **This is a new word in a checkpoint and in the order log**: older saves stay readable, but a save with it cannot be read by an older build. The owner decides that.
3. **Both clients**: the button "Send Emissary" in F3 for every civ in contact, a list of the lines that apply, the civ's answers in the installation's words. Chosen gold and units by lists that are there already.
4. **The old peace talk** (`engine-peace-v1`) stays for games of the older opponents, which have no moods. There the button goes on offering peace alone.

## Open for the owner

- The word in saved games (step 2).
- **Scenarios.** Their computer civs play by the older rules and have no moods; without them there is nothing to answer with. An audience there waits until scenarios are played by the original's AI, and that is a decision of its own.
- A recommendation: steps 1 to 3 without maps first. Peace, tribute, withdrawal and gifts are what one misses in a war; maps are rarely asked for.

## What may go wrong

- The menu shows lines by the treaty word and the "Senate"; scenarios without a Senate answer otherwise (known from the talks).
- A gift of a unit changes its owner and home: `losses` and transports must be looked at (what is aboard).
- The original lets one ask again at once; patience (`0x5f68c7`) is its only brake. It must be kept as it is, or tribute becomes a gold mine.
