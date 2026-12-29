# An audience that the person asks for: the interface (steps 1 and 2 of `audience-plan.md`)

State 2026-12-29: agreed with the design session. Part (a) is in the engine and *native*: `tools/audience_check.py` runs 4,000 whole audiences (`0x450421` begun by the person, with the menu `0x450115`, the answers `0x44b755` and the presents `0x44f361`) in the unpatched program, and ours is the same in all: each box, each line shown, each list, the draws, gold, treaties, advances, moods, patience, units and their counts. No client begins one yet.

## How it goes in the original

A person's audience is **the same talk** as a meeting's (`0x450421`), begun with one flag. So before the menu the civ may demand tribute, declare war, propose peace or ask for an advance, as it does now. What the flag changes:

* Its patience (`0x5f68c7`) is not set back to 0. If it is used up and the two have spoken lately, the civ throws the envoy out (`OUTAHERE`, `OUTAHEREALLY`) and nothing more happens.
* The person is not asked whether to receive an emissary.

Then the menu opens, again and again. Each line taken costs the civ a point of patience; when it has none left it ends the talk (`PATIENCE`, `PATIENCEALLY`). A present of gold or an advance gives two points back, the next three, and so on. **A tribute or an ally's present uses up all of it at once**, so one can ask for it once in an audience; and money comes only if the last talk was at least eight turns ago.

## The orders

| Command | Word in checkpoint | When |
|---|---|---|
| `Command::Audience { civ }` | `audience CIV` | the person's turn, no question open |
| `Command::AnswerAudience { decision, choice }` | `audience-choice DECISION CHOICE` | answers `Decision::Audience`; `choice` is an index into `choices` |
| `Command::AnswerEmissary { decision, yes }` | as now | the talk's yes-or-no boxes stay `Decision::Emissary` |

`HumanSession::audience(civ) -> Result<(), &'static str>` says whether the button is there, and if not, why (`engine::human::NO_SUCH_TALKS`, `A_QUESTION_IS_OPEN`, and three others): only in games against `original-units-1` without a scenario and with whole talks; a living computer civ; contact; no other question open. In all other games the button goes on offering peace alone. When it says `Ok` the order is accepted; the civ may still throw the envoy out.

## The new question

```rust
Decision::Audience {
    id: u64,
    civ: u8,
    /// The box in Game.txt: DIPLOMACYMENU, GIFTMENU, TECHGIFT, TECHGIFT2, MONEYGIFT, MILITARYSOURCE,
    /// or "MILITARYUNIT", which is ours: the original shows its list of units there.
    key: &'static str,
    /// The person's gold as the talk stands now.
    gold: i32,
    about: About,
    choices: Vec<AudienceChoice>,
}

enum AudienceChoice {
    /// Always the first (index 0): goodbye in the menu, "never mind" elsewhere. Escape sends 0.
    Leave,
    /// A line of the box, by its number in Game.txt (0 is Leave).
    Line(u8),
    Advance(u8),
    Gold(i32),
    City(Entity),
    Unit(Entity),
}
```

* **DIPLOMACYMENU** has only the lines that apply, as `Line(n)`: 1 alliance (under a peace), 2 peace (neither peace nor alliance), 3 an ally's gift, 4 tribute (the person is no Republic or Democracy, no ally), 5 withdraw your troops (peace; not while the treaty is new), 6 cancel the alliance, 7 a proposal, 8 a gift. **Line 7 is left out until part (b).** Exchange of maps is left out altogether.
* **GIFTMENU**: 1 an advance, 2 gold, 3 a unit. For an advance the civ names the one or two it wants most (`TECHGIFT`, `TECHGIFT2`, as `Advance`); the person cannot offer another. Gold: up to four sums, a quarter, half, three quarters and all of it, in fifties (`Gold`). A unit: first the city, then the unit in it.

## What is said

The civ's answers come as `Dispatch::Spoke { civ, key, gold, about }` as now, before the next question, with the keys of Game.txt: `PEACENO…`, `ALLIANCENO…`, `NOBETRAYWEAK`, `PERHAPSBYE`, `PERHAPSSOLIDARITY`, `PERHAPSTHANKSANYWAY`, `PROVOKE0..2`, `APOLOGIZE`, `GIVEMORE`, `GIVEMOREALLY`, `GIVEMORECIV`, `SYMPATHY`, `TAUNTALLY`, `FEEBLE`, `FEEBLEALLY`, `CANCELALLY`, `NOVIOLATORS`, `KNOWNO`, `WASTING`, `ACCEPT`, `MILITARYNONE`, `MILITARYNO`, `BREAKTHROUGH`, `EXCHANGEGIFT2`, `HOWDY`, `HOWDYPEACE`, `HOWDYALLY`, `DOODY`, `DOODYALLY`, `PATIENCE`, `PATIENCEALLY`, `OUTAHERE`, `OUTAHEREALLY`, `CANCELALLIANCE0`, `ALLIANCE`, `TREATY`, besides all that a meeting's talk says. Yes-or-no questions: `PERHAPSSECRET0` and `1` (an advance), `PERHAPSTHROWIN0` and `1` (gold), `PERHAPSSOLIDARITY` (a third civ), `SELLTECH2` (an advance and its price). After the talk there is no result of its own: the last thing said, and the view.

## Two things a client must know

* **The world changes when the talk is over.** Until then the talk runs on a copy, as an emissary's does: gold, treaties and units in the view stand as before, so show `gold` of the question. A list of units is that of the copy (one given away is gone from it).
* A save during a talk holds the answers given so far.

## Saves

New words only: `audience`, `audience-choice`, and `Q TURN PERSON audience CIV ANSWERS` in the order log. Older saves and recordings read and play as before; a save with an audience in it cannot be read by an older build. No correction is needed as far as is seen: the computers play differently only after a person has asked for an audience.

## Kept from the original, and engine policy

* Kept: who has broken more than two promises (four for a peace) is told `NOBETRAYWEAK`, weak or not; the lesser of two advances is thanked for by the worth of the better one; the money an ally takes for an advance goes to nobody; a new peace or alliance does not renew the date by which a tribute is measured.
* Engine policy: the cargo of a ship that is given away no longer names it as its ship, and a unit's Go To is forgotten. Only units of the person's own are listed.
* Not said, in no talk of ours: troops of the person's near the civ's cities (`PLEASECITIES`, `0x524d40`), and the news of a civ's schism (`0x45425e`).

## Texts for the shared registries

**CHANGELOG** (when the clients have it)

> **Send an emissary.** Against the original's AI you can now begin a talk yourself: ask for peace, an alliance, tribute or that troops withdraw, end an alliance, or give an advance, gold or a unit.

**docs/evidence/README.md**

> [`audience.json`](audience.json) and [`audience-vectors.txt`](audience-vectors.txt) (`tools/audience_check.py`): a person's audience, 4,000 whole talks; replayed by `native_audience_vectors`.

**docs/evidence/mutations/README.md** (all under `crates/engine/src/`)

> Filter `native_audience`: `audience.json` (`native_ai/parley/audience.rs`): 34; `audience-talk.json` (`native_ai/parley.rs`): 10. Filter `an_audience`, `--test person_against_ai`: `audience-session.json` (`human/dispatch.rs`): 3; `audience-log.json` (`player.rs`): 1.

**Changed pinned files**: `crates/engine/src/player.rs`, `human.rs`, `human/checkpoint.rs`; `crates/totui/src/client/mod.rs`.
