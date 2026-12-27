# The program for the Falklands: how it is judged

`tools/player/falklands.py` (the plan) on `tools/player/skills.py` (what it can do in any scenario).

**Criterion, written before the games were played.** Seeds 1001 to 1024, never run before, against
`original-units-1`; each game played straight through once, nothing taken back, the program as committed with this text. Good
is a victory (decisive or marginal, by the scenario's thresholds) in at least 20 of 24. A crash is a loss. If it fails, the
lost games are read, the program is changed, and the next judgement takes new seeds.

Development used seeds 2 to 21, played many times. They say nothing about how good it is.
