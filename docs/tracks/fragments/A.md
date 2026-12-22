# Track A fragments: v0.27.0 release record, #743, #744

## `AGENTS.md`

`AGENTS.md` has no v0.27.0 section yet. Insert this directly under `## Status shorthand`, above `### v0.26.0 release (2026-12-17)`:

```markdown
### v0.27.0 release (2026-12-22): the original unit AI, ported block by block

**v0.27.0 is RELEASED** at exactly reviewed SHA
`1ede7aaf73c3db5b730bf17db71b12b2251c0424` (Codex (GPT-6) AGREE on #738 round
2 after round 1's BLOCK at `e8abd30` on #739-#742, fixed by `1ede7aa`).
Follow-ups #743 (keyboard-help rows under the Close buttons) and #744 (the
unit loop's transport retry is in the first pass, prose only) are fixed after
the tag. The release was created by the owner. Theme: the rest of the unit AI
`0x50ee31`, its dispatcher `0x51b2bf` and the computer civ's unit loop
`0x51b414` are ported as native-checked kernels under
`crates/engine/src/ai_ferry/`, **not wired** into the built-in AI (the wiring
is the owner's decision). Release notes: `CHANGELOG.md` `[0.27.0]`;
readiness: `docs/v0.27.0-readiness.md`.
```

## `docs/v0.27.0-readiness.md`

Replace the `Status:` line with:

```markdown
Status: **released** as `v0.27.0` at exactly reviewed SHA `1ede7aaf73c3db5b730bf17db71b12b2251c0424` (Codex (GPT-6) AGREE on #738 round 2, after round 1's BLOCK at `e8abd30`; findings #739-#742 fixed by `1ede7aa`). Previous tag: `v0.26.0` (`7e614be29a9d0353fc4b663a5b29c4f7fa08dc53`). The agent never launches the review; the release was created by the owner.
```

## `CHANGELOG.md`

Header date (the release was published on 2026-12-22): replace the `[0.27.0]` header with:

```markdown
## [0.27.0] — The original unit AI ported block by block (native-checked, unwired) — 2026-12-22
```

Under `## [Unreleased]`:

```markdown
- **Keyboard help clear of its buttons** (#743): the help overlay's rows end above both Close buttons. The City window section moved to the
  right column and Orders to the left, so the columns hold 28 and 29 rows; the layout test checks every row against the canvas and both buttons.
- **The AI unit loop's transport retry is documented in the first pass** (#744): prose only; the kernel and its vectors already had it there.
```

## `docs/evidence/README.md`

Section "The computer civ's unit loop (`0x51b414`)": replace

```markdown
the scenario case skips non-air units in the first pass; the second pass runs a
transport at sea with a stack and no moves left once more when its cargo flags meet the civs present or the site test accepts.
```

with

```markdown
the scenario case skips non-air units in the first pass; in the first pass only, a
transport at sea with a stack and no moves left is run once more when its cargo flags meet the civs present or the site test accepts (#744).
```

## `docs/scenario-engine-baseline.json` and `docs/evidence/scenario-inventory-v1.json`

Refresh the baseline hash of routes.rs and regenerate the inventory. `crates/totui/src/client/routes.rs`:

- old: `3b485873993aaf6636a329976936cf708f37bbba65ce84561884242a8bd18035`
- new: `036c9aa62485bfc2e01d420457a649bede0078d1484293b9d807bae038c2c3ea`

No other pinned file changed. `tools/scenario_inventory.py --compact --out <new file>` exits 1 because the report counts inspection errors, but it does write the file; only `baseline_sha256` and `full_report_sha256` differ from the committed inventory. This branch leaves both files unrefreshed, so its inventory test fails until this is applied.
