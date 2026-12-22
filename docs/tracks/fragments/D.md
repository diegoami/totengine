# Track D: composed replay of `0x50ee31`, replacements for the text registered in 3659949

Each old text occurs exactly once in its file. No other registry text changes.

## `AGENTS.md`

Old:
````
replays **the generic role code in sequence**, `0x518349` to the return
````
New:
````
replays **the role-`0x15` settler block and the generic role code in sequence**, `0x517c24` to the return
````

Old:
````
247 breakages killed
````
New:
````
267 breakages killed
````

Old:
````
**Open:** the sequence `0x50ee31..0x518349`,
````
New:
````
**Open:** the sequence `0x50ee31..0x517c24`,
````

## `CHANGELOG.md`

Old:
````
**The unit AI's generic role code replays in sequence** (groundwork, not wired): `0x518349` to the return
````
New:
````
**The unit AI's generic role code replays in sequence** (groundwork, not wired): the role-`0x15` settler block `0x517c24` to the return
````

Old:
````
no mismatch in a block kernel, 247 mutations killed.
````
New:
````
no mismatch in a block kernel, 267 mutations killed.
````

## `docs/evidence/README.md`

Old:
````
## The unit AI's generic role code in sequence (`0x518349` to the return)
````
New:
````
## The unit AI's settler block and generic role code in sequence (`0x517c24` to the return)
````

Old:
````
it enters the unpatched civ2.bak routine `0x50ee31` once, at `0x518349`, from a sentinel frame
````
New:
````
it enters the unpatched civ2.bak routine `0x50ee31` once, at `0x517c24`, from a sentinel frame
````

Old:
````
**247 breakages**, 2 documented equivalents, [`mutations/ai-whole.json`]
````
New:
````
**267 breakages**, 2 documented equivalents, [`mutations/ai-whole.json`]
````

Old:
````
Sequence coverage: `0x518349..0x51b2ba`, that is the go-to,
````
New:
````
Sequence coverage: `0x517c24..0x51b2ba`, that is the role-`0x15` settler block, the go-to,
````

Old:
````
Cases reaching each block entry are in the report (`cases_reaching`).
````
New:
````
Cases reaching each block entry (of 2,000): `0x5125a8` 44, `0x517c24` 2000, `0x518349` 1617, `0x518588` 1403, `0x51890d` 1275, `0x518a71` 1299, `0x518c32` 1299, `0x518e9b` 1130, `0x519484` 1114, `0x519547` 1114, `0x519949` 1112, `0x519b27` 556, `0x519cc9` 421, `0x51a01d` 293, `0x51a634` 302, `0x51a65f` 863, `0x51a76d` 961, `0x51a820` 960, `0x51aade` 960, `0x51abec` 1299, `0x51aca2` 1116, `0x51add9` 1941, `0x51b2ba` 1956. `0x518349` is covered as reached from `0x517c24`, not entered on its own: for a role other than `0x15` the settler block reads that role, writes nothing and jumps there. 488 cases have role `0x15`; 383 end inside the settler block.
````

Old:
````
is in slot 0 in 570 of the 2,000 cases.
````
New:
````
is in slot 0 in 582 of the 2,000 cases.
````

Old:
````
What the composed replay does **not** check: `0x50ee31..0x518349` (the prologue and every section before the generic role code)
````
New:
````
What the composed replay does **not** check: `0x50ee31..0x517c24` (the prologue and every section before the role-`0x15` block)
````

Old:
````
a go-to unit at the walk), added
````
New:
````
a go-to unit at the walk, the settler block with its gates open), added
````

Old:
````
the code from `0x518349` to the return is also replayed in sequence (above)
````
New:
````
the code from `0x517c24` to the return is also replayed in sequence (above)
````

Old:
````
a composed replay of `0x50ee31..0x518349`, and the wiring
````
New:
````
a composed replay of `0x50ee31..0x517c24`, and the wiring
````

## `docs/evidence/mutations/README.md`

Old:
````
| 247 (+2 equivalents, below) |
````
New:
````
| 267 (+2 equivalents, below) |
````

## `docs/remote-handoff.md`

Old:
````
  `0x518349` to the return is replayed in sequence
````
New:
````
  `0x517c24` to the return is replayed in sequence
````

Old:
````
Not done: the composed replay of `0x50ee31..0x518349` and the wiring
````
New:
````
Not done: the composed replay of `0x50ee31..0x517c24` and the wiring
````
