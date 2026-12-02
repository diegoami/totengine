# Milestone 17 import progress

The scope is the six-slice plan on
[#197](https://github.com/diegoami/totengine/issues/197#issuecomment-7010227263)
and the frozen [classic-surface-032-v1 contract](scenario-entry-contract.md).
The first positive candidate is the pinned `Original/Ph_Auto2.SAV`; an
independently admitted SCN context is separate. No profile is admitted yet.


## Owner pause at Turn 65 (2026-12-02)

Per-turn Milestone 17 staging is paused by owner decision. The direction is
under discussion in [#570](https://github.com/diegoami/totengine/issues/570). Resume per-turn staging only
on explicit owner instruction. [Candidate general rules and evidence](https://github.com/diegoami/totengine/issues/570#issuecomment-7356697385)
are listed on the issue for discussion.

### Last staged and witnessed boundary

Turn 65 is the end of staging. The top draft is [#608](https://github.com/diegoami/totengine/pull/608) at
`4a023c02c7be060b68fd056dfeaddb2bea6b63e3` (schema 118), stacked on the
[annual refresh](https://github.com/diegoami/totengine/blob/4a023c02c7be060b68fd056dfeaddb2bea6b63e3/docs/evidence/import-turn65-annual.json) and
[opening focus and 32 Wait/Skip cases](https://github.com/diegoami/totengine/blob/4a023c02c7be060b68fd056dfeaddb2bea6b63e3/docs/evidence/import-turn65-opening.json).
The last prepared native witness covers civ 5 slot 30's two moves
(45,43) → (46,42) → (47,41). Each spends three thirds, and the second puts
slot 30 above slot 10. The selected view retains 60 explored tiles and
CRT `50c31f06`. [Turn 65 civ-5 report](https://github.com/diegoami/totengine/blob/4a023c02c7be060b68fd056dfeaddb2bea6b63e3/docs/evidence/import-turn65-civ5-arrival.json)

The installed all-Skip continuation on that head reaches the Turn 66
human opening with all 60 explored tiles. This measures the engine
continuation. Native actions after the two measured civ-5 moves,
including the rest of civ 5's pass, civs 6 and 7, the Turn 66 annual
callback and the Turn 66 opening, remain unwitnessed. The queued Turn 66
export and native probe were stopped before either produced an export
or a report. The unpublished local worktree was left in place.

The separate checked-entry candidate [#528](https://github.com/diegoami/totengine/pull/528) at
`1e927d4535149d0b2b2ecaa08406bc7dc456434d` still requires independent
review of phase, knowledge continuation and normalization under
`classic-surface-032-v1`. Profile admission, owner acceptance on both
clients, and the focus-stealing Windows input check remain open.
Broader SCN, map and extension profiles and original-AI behavior have
their own evidence boundaries.

### Verification at the pause

The installed replay, native report reproduction, formatting, strict
Clippy and hosted Rust workspace, autoplay, Python probe toolchain and
GitGuardian checks passed for [#606](https://github.com/diegoami/totengine/pull/606), [#607](https://github.com/diegoami/totengine/pull/607) and [#608](https://github.com/diegoami/totengine/pull/608).
The opening replay covers all 32 Wait/Skip combinations and checkpoint
determinism. The movement replay covers the packed unit and occupancy
changes, checkpoint determinism and the follow-on engine continuation.

Older hosted check exceptions are recorded in the affected PR bodies.
[#595](https://github.com/diegoami/totengine/pull/595),
[#596](https://github.com/diegoami/totengine/pull/596),
[#597](https://github.com/diegoami/totengine/pull/597) and
[#598](https://github.com/diegoami/totengine/pull/598) have passing
GitGuardian results and exact-head generated autoplay reruns
([#595](https://github.com/diegoami/totengine/actions/runs/46956324595),
[#596](https://github.com/diegoami/totengine/actions/runs/46956336663),
[#597](https://github.com/diegoami/totengine/actions/runs/46956346164),
[#598](https://github.com/diegoami/totengine/actions/runs/46956357990)).
Their hosted Rust workspace and Python probe toolchain did not start.
Those jobs have no manual dispatch. GitHub reported that some triggering
events were lost and could not be replayed automatically.
[GitHub incident](https://www.githubstatus.com/api/v2/incidents/unresolved.json)

[#600](https://github.com/diegoami/totengine/pull/600) has passing hosted
Rust, autoplay and Python jobs. Its GitGuardian check suite is queued
with no check run attached at the pause.

### Open stack from base to tip

Each base is listed before its children. The base column records GitHub's
current target, including the branch points for the prepared-entry review
and diagnostics.

| Draft PR | Base PR or branch | Exact head | Slice |
| --- | --- | --- | --- |
| [#466](https://github.com/diegoami/totengine/pull/466) | `m17-civ5-turn50` | `eb7a6a1306510e32417c6d52dc3b3db8d1d7bece` | Measure civ 5's turn-50 city entry from the linked replay stack |
| [#467](https://github.com/diegoami/totengine/pull/467) | [#466](https://github.com/diegoami/totengine/pull/466) | `996d4e1c8725f6e59caeb8eb074dd5e3c7a0a4a9` | Retain saved knowledge through civ 5’s linked city entry |
| [#468](https://github.com/diegoami/totengine/pull/468) | [#467](https://github.com/diegoami/totengine/pull/467) | `e76dd45c23ba9569ef27da0a0cae8faf8e5ca741` | Measure civ 7’s turn-50 road step and exhausted stack attempt |
| [#469](https://github.com/diegoami/totengine/pull/469) | [#468](https://github.com/diegoami/totengine/pull/468) | `386e59605992ab5a88cdfc57c7dd54d366199554` | Retain the saved view through civ 7’s turn-50 road exhaustion |
| [#470](https://github.com/diegoami/totengine/pull/470) | [#469](https://github.com/diegoami/totengine/pull/469) | `611a534be4178fd375e4c24bfe0de839888520c7` | Measure civ 7’s later stack arrival from off-road |
| [#471](https://github.com/diegoami/totengine/pull/471) | [#470](https://github.com/diegoami/totengine/pull/470) | `4f11d72a141d4a352102f0622a8d7d48e01c2a61` | Retain saved knowledge through civ 7’s off-road stack arrival |
| [#472](https://github.com/diegoami/totengine/pull/472) | [#471](https://github.com/diegoami/totengine/pull/471) | `98f8add6082f992f1d62a0e56654b1862a9522b3` | Measure the first turn-51 refusal after native movement refresh |
| [#473](https://github.com/diegoami/totengine/pull/473) | [#472](https://github.com/diegoami/totengine/pull/472) | `12eb1a925ee7c3491abcf7a6157b8cbe7e8776de` | Preserve saved knowledge through the first turn-51 refusal |
| [#474](https://github.com/diegoami/totengine/pull/474) | [#473](https://github.com/diegoami/totengine/pull/473) | `87a0270b283ce88d4ac9a35a6bad8386881602ea` | Measure civ 2’s turn-51 eastward retry exhaustion |
| [#475](https://github.com/diegoami/totengine/pull/475) | [#474](https://github.com/diegoami/totengine/pull/474) | `e2be6386d69c2314374f56c6e9ce39fc0ed1b647` | Carry the saved view through turn-51 retry exhaustion |
| [#476](https://github.com/diegoami/totengine/pull/476) | [#475](https://github.com/diegoami/totengine/pull/475) | `c86c5f6150b3a7b11fdb28febd479972ad6260ea` | Measure the turn-51 human input poll and first Wait |
| [#477](https://github.com/diegoami/totengine/pull/477) | [#476](https://github.com/diegoami/totengine/pull/476) | `10beb276fc0b43d6ad46830841611a26f71f98fd` | Replay the witnessed first human Wait on turn 51 |
| [#478](https://github.com/diegoami/totengine/pull/478) | [#477](https://github.com/diegoami/totengine/pull/477) | `6138a035d2f2d4dfe6722bc685e5c69be0d3c996` | Measure the recurring turn-51 human Wait cycle |
| [#479](https://github.com/diegoami/totengine/pull/479) | [#478](https://github.com/diegoami/totengine/pull/478) | `f1158e93d7eb553a4aedf41681ffb7ec79252e64` | Replay the checked turn-51 human Wait cycle |
| [#480](https://github.com/diegoami/totengine/pull/480) | [#479](https://github.com/diegoami/totengine/pull/479) | `877b77bb2caeb2891125b755a26dbbb5d98d8ec0` | Measure turn-51 Skip before and after the first Wait |
| [#481](https://github.com/diegoami/totengine/pull/481) | [#480](https://github.com/diegoami/totengine/pull/480) | `7dbc3a4d5db8729310e1ced5521dca87cd017a67` | Replay the two witnessed human Skip orders on turn 51 |
| [#482](https://github.com/diegoami/totengine/pull/482) | [#481](https://github.com/diegoami/totengine/pull/481) | `247b0b1d99d7c18889610e79ca75e1a7e32f2275` | Verify the turn-51 human northwest city departure |
| [#483](https://github.com/diegoami/totengine/pull/483) | [#482](https://github.com/diegoami/totengine/pull/482) | `63f7f2389345b15aca621f2d63a0de87cca9ff82` | Verify turn-51 new sight and measure the field-stack boundary |
| [#484](https://github.com/diegoami/totengine/pull/484) | [#483](https://github.com/diegoami/totengine/pull/483) | `e0cb463489ef63df67fe2c7944031d8538e6f6e6` | Replay the witnessed turn-51 city-to-field stack arrival |
| [#485](https://github.com/diegoami/totengine/pull/485) | [#484](https://github.com/diegoami/totengine/pull/484) | `5c276bb541a44f4e38f2de83da1ff8c460d3d263` | Measure civ 5’s turn-51 exhaustion from the 60-tile boundary |
| [#486](https://github.com/diegoami/totengine/pull/486) | [#485](https://github.com/diegoami/totengine/pull/485) | `aea589c8a8fa94088596a708053f46356c9bfe29` | Retain the turn-51 saved view through civ 5’s exhaustion |
| [#487](https://github.com/diegoami/totengine/pull/487) | [#486](https://github.com/diegoami/totengine/pull/486) | `95ded7f24d990ecc692b01df931212436ea3eebc` | Measure the first turn-51 civ-5 combat after exhaustion |
| [#488](https://github.com/diegoami/totengine/pull/488) | [#487](https://github.com/diegoami/totengine/pull/487) | `178a420b4392dbf0cea4afe0807de26e35b3fce9` | Retain the turn-51 saved view through civ 5’s witnessed attack |
| [#489](https://github.com/diegoami/totengine/pull/489) | [#488](https://github.com/diegoami/totengine/pull/488) | `6ba27a9792f368a887aac2ef84f394e765490d78` | Measure civ 7’s turn-51 founding from the 60-tile boundary |
| [#490](https://github.com/diegoami/totengine/pull/490) | [#489](https://github.com/diegoami/totengine/pull/489) | `ce08196fe2d21b69ca930d76e7cebb486e2e6eaf` | Preserve the saved view through civ 7’s turn-51 founding |
| [#491](https://github.com/diegoami/totengine/pull/491) | [#490](https://github.com/diegoami/totengine/pull/490) | `abb7087faf056c08d73f3891a28907a86d0ba300` | Measure civ 7’s turn-51 slot-33 stack refusal |
| [#492](https://github.com/diegoami/totengine/pull/492) | [#491](https://github.com/diegoami/totengine/pull/491) | `0fc634be9a1d62c04ce818b9f6ddc94dcafdc377` | Preserve the saved view through civ 7’s turn-51 stack refusal |
| [#493](https://github.com/diegoami/totengine/pull/493) | [#492](https://github.com/diegoami/totengine/pull/492) | `fdfeb3ed1107bc5e6387c870373df3f0b330a670` | Measure civ 7’s turn-51 slot-42 stack refusal |
| [#494](https://github.com/diegoami/totengine/pull/494) | [#493](https://github.com/diegoami/totengine/pull/493) | `5979cf410535bb1389f2e6df582b38b25efd6578` | Preserve the saved view through civ 7’s slot-42 refusal |
| [#495](https://github.com/diegoami/totengine/pull/495) | [#494](https://github.com/diegoami/totengine/pull/494) | `4760ffc3fe3607255fd56cc52c4efc514e4c29f8` | Preserve the saved view through civ 7’s retries and human turn 52 |
| [#496](https://github.com/diegoami/totengine/pull/496) | [#495](https://github.com/diegoami/totengine/pull/495) | `7da71d3a1d9e584b08f383655e80b28693bdd72e` | Refresh saved movement at the turn-51 annual boundary |
| [#497](https://github.com/diegoami/totengine/pull/497) | [#496](https://github.com/diegoami/totengine/pull/496) | `df2065d6b9aac90266655ad28a2004b549e82c12` | Separate city production from civ 2’s turn-52 AI planning |
| [#504](https://github.com/diegoami/totengine/pull/504) | [#497](https://github.com/diegoami/totengine/pull/497) | `e1a1a2dae7e1498510a7ee013dcb8e734058be05` | Stage turn-52 field-stack focus, Wait and Skip |
| [#505](https://github.com/diegoami/totengine/pull/505) | [#504](https://github.com/diegoami/totengine/pull/504) | `89e50236179987172901839efa263ec8d9d4991a` | Stage slot 36’s turn-52 Wait and Skip |
| [#506](https://github.com/diegoami/totengine/pull/506) | [#505](https://github.com/diegoami/totengine/pull/505) | `05c4c2e53dc2b4768825b1b0081f450c30f8f826` | Stage slot 18’s turn-52 Wait and Skip |
| [#507](https://github.com/diegoami/totengine/pull/507) | [#506](https://github.com/diegoami/totengine/pull/506) | `74c2cb249755d3ac5c29fd2931e39cfde1f29d46` | Stage slot 9’s turn-52 Wait and Skip |
| [#508](https://github.com/diegoami/totengine/pull/508) | `main` | `164207fcb950a071794669c5b1cca96a142f7432` | Cover turn-52 client input and schema-38 behavior |
| [#509](https://github.com/diegoami/totengine/pull/509) | [#508](https://github.com/diegoami/totengine/pull/508) | `57788029b83859ba7c4988f4ac705dd2c9d5870f` | Measure turn-52 slot-6 input and selector resets |
| [#510](https://github.com/diegoami/totengine/pull/510) | [#509](https://github.com/diegoami/totengine/pull/509) | `2e67c385a5f4aaa083883c317970a7e2032e72f4` | Stage slot 6’s turn-52 Wait and Skip resets |
| [#511](https://github.com/diegoami/totengine/pull/511) | [#510](https://github.com/diegoami/totengine/pull/510) | `fb866a9c9aecd2c339afa7995ca30f9b1476a262` | Preserve the saved view through civ 5’s turn-52 combat |
| [#512](https://github.com/diegoami/totengine/pull/512) | [#511](https://github.com/diegoami/totengine/pull/511) | `dc8d11d6242a958f3ffa26bff2fa46137bff12b5` | Preserve the saved view through civ 6’s turn-52 founding |
| [#513](https://github.com/diegoami/totengine/pull/513) | [#512](https://github.com/diegoami/totengine/pull/512) | `8bd27c6ce94c986a12322a41afc71a4d60029b6b` | Preserve the saved view through civ 7’s turn-52 stack arrival |
| [#515](https://github.com/diegoami/totengine/pull/515) | [#513](https://github.com/diegoami/totengine/pull/513) | `82453c3edabd133434ae9ab39ec25474b4935827` | Refresh saved movement and select opening focus on turn 53 |
| [#516](https://github.com/diegoami/totengine/pull/516) | [#515](https://github.com/diegoami/totengine/pull/515) | `249a508f598e25bccab35d8e6921a75a87fb34c8` | Stage Wait and Skip on the turn-53 field stack |
| [#517](https://github.com/diegoami/totengine/pull/517) | [#516](https://github.com/diegoami/totengine/pull/516) | `9a40ec041cf60c4e79b7eb322dfbf907e3cb86e3` | Stage Wait and Skip for slot 18 on turn 53 |
| [#518](https://github.com/diegoami/totengine/pull/518) | [#516](https://github.com/diegoami/totengine/pull/516) | `6d277426fc08db663b9a2e822e8ea2f7cde2fc5f` | Prepare a checked temporary world from saved live records |
| [#519](https://github.com/diegoami/totengine/pull/519) | [#518](https://github.com/diegoami/totengine/pull/518) | `50358997242aea228d45f2c1b28b44f37e8b0ad3` | Bind saved-human knowledge to the checked temporary world |
| [#520](https://github.com/diegoami/totengine/pull/520) | [#519](https://github.com/diegoami/totengine/pull/519) | `0e2ebb7a8212af69a1cf5547b606b89eaece3ba6` | Check saved human input readiness on the normalized session |
| [#521](https://github.com/diegoami/totengine/pull/521) | [#517](https://github.com/diegoami/totengine/pull/517) | `34cba42e950c5a483451670c0de54089d5d674f0` | Stage Wait and Skip for slot 9 on turn 53 |
| [#522](https://github.com/diegoami/totengine/pull/522) | [#520](https://github.com/diegoami/totengine/pull/520) | `32d27998c794ee5b4700e88566cf5213f66267d8` | Submit the witnessed first move through the normalized session |
| [#523](https://github.com/diegoami/totengine/pull/523) | [#522](https://github.com/diegoami/totengine/pull/522) | `084e63a123727db162cb8fea97f4cefd12ada4cb` | Bind the prepared Classic checkpoint and test bounded continuation |
| [#524](https://github.com/diegoami/totengine/pull/524) | [#521](https://github.com/diegoami/totengine/pull/521) | `9c069f7d7707fbda9d9cd4f83ab3a21a56ba9ec4` | Stage the last turn-53 input and selector reset |
| [#525](https://github.com/diegoami/totengine/pull/525) | [#523](https://github.com/diegoami/totengine/pull/523) | `4fd5fa3c87f0bb8cf0b600f02bc499630069a5ec` | Open the checked Original save atomically in both clients |
| [#526](https://github.com/diegoami/totengine/pull/526) | [#524](https://github.com/diegoami/totengine/pull/524) | `5362445131c23a23119863d1b2e889349d158f54` | Preserve the saved view through civ 7’s turn-53 stack arrival |
| [#527](https://github.com/diegoami/totengine/pull/527) | [#526](https://github.com/diegoami/totengine/pull/526) | `91fd2753e55c3ed67b708d2e82db9b3dbdd10ee2` | Review the prepared Classic entry with the checked turn-53 replay |
| [#528](https://github.com/diegoami/totengine/pull/528) | [#527](https://github.com/diegoami/totengine/pull/527) | `1e927d4535149d0b2b2ecaa08406bc7dc456434d` | Use the witnessed turn-53 continuation for prepared Classic entry |
| [#529](https://github.com/diegoami/totengine/pull/529) | [#526](https://github.com/diegoami/totengine/pull/526) | `37de237c90bbe0f9beadb1c2c8fed8976ee5cbaf` | Stage the turn-53 civ-7 westward movement exhaustion |
| [#530](https://github.com/diegoami/totengine/pull/530) | [#529](https://github.com/diegoami/totengine/pull/529) | `001a02b902c40cd38c6f3124fd5c0e722430a40e` | Stage the turn-54 movement refresh and civ-2 city entry |
| [#531](https://github.com/diegoami/totengine/pull/531) | [#530](https://github.com/diegoami/totengine/pull/530) | `12062965d93afcc8633eea2fdfe4859c54f47ff4` | Stage civ 2’s hidden founding on turn 54 |
| [#532](https://github.com/diegoami/totengine/pull/532) | [#531](https://github.com/diegoami/totengine/pull/531) | `98e24e15019378298883b0a0a62dc2bf9d5a6dbd` | Stage the turn-54 opening focus and first field inputs |
| [#533](https://github.com/diegoami/totengine/pull/533) | [#532](https://github.com/diegoami/totengine/pull/532) | `e5ed81d42a82c04c47c46c41f3ff3dd3061cb367` | Stage the remaining turn-54 inputs and selector reset |
| [#534](https://github.com/diegoami/totengine/pull/534) | [#533](https://github.com/diegoami/totengine/pull/533) | `91f1c1a26c24f8dac72a9c7248616f8ff5046a7f` | Stage checked turn-54 civ-5 founding |
| [#535](https://github.com/diegoami/totengine/pull/535) | [#534](https://github.com/diegoami/totengine/pull/534) | `93c64026a9a20e5f0e9308f0585a09250793868c` | Stage checked turn-54 civ-7 westward arrival |
| [#536](https://github.com/diegoami/totengine/pull/536) | [#528](https://github.com/diegoami/totengine/pull/528) | `284d45da75176cc19e0b83d61de474d69538f43c` | Explain unsupported scenarios in checked entry |
| [#537](https://github.com/diegoami/totengine/pull/537) | [#535](https://github.com/diegoami/totengine/pull/535) | `57481e583da15c90ffc9ae88648fe811b9b8adb3` | Stage checked turn-55 annual update and opening orders |
| [#538](https://github.com/diegoami/totengine/pull/538) | [#537](https://github.com/diegoami/totengine/pull/537) | `b60b2a5208e8465306c6244533ef753a54ccf94f` | Stage checked turn-55 remaining orders and selector reset |
| [#539](https://github.com/diegoami/totengine/pull/539) | [#538](https://github.com/diegoami/totengine/pull/538) | `9d35dc29b645c05f7074df2acf933ddec59f5d28` | Stage checked turn-55 civ-7 southward arrival |
| [#540](https://github.com/diegoami/totengine/pull/540) | [#539](https://github.com/diegoami/totengine/pull/539) | `00151fbef7747fbe5c7228fe3865a5a82444274d` | Stage checked turn-55 partial move into the southern stack |
| [#541](https://github.com/diegoami/totengine/pull/541) | [#540](https://github.com/diegoami/totengine/pull/540) | `a26805e30a2a9c169e5afbca13ec783c587c78b4` | Stage checked turn-56 visible naval arrival |
| [#542](https://github.com/diegoami/totengine/pull/542) | [#541](https://github.com/diegoami/totengine/pull/541) | `01e4f44100e08ef37166bba9191e3606f4576816` | Stage checked turn-56 input chain and naval memory update |
| [#543](https://github.com/diegoami/totengine/pull/543) | [#542](https://github.com/diegoami/totengine/pull/542) | `bc592084477428911fb603c59f0f524d4bffeaf3` | Stage checked turn-56 northward city entry |
| [#544](https://github.com/diegoami/totengine/pull/544) | [#543](https://github.com/diegoami/totengine/pull/543) | `773bc0c5521aaf0c0923e77bf385a280b3289fd7` | Stage checked turn-56 southward stack arrival |
| [#545](https://github.com/diegoami/totengine/pull/545) | [#544](https://github.com/diegoami/totengine/pull/544) | `c77bb03941145c2bfb44794f395789eea5618040` | Stage checked turn-56 eastward stack transfer |
| [#546](https://github.com/diegoami/totengine/pull/546) | [#545](https://github.com/diegoami/totengine/pull/545) | `57d68b7199075f750cb85b2534f3861c6c9a638b` | Stage checked turn-57 annual movement refresh |
| [#547](https://github.com/diegoami/totengine/pull/547) | [#546](https://github.com/diegoami/totengine/pull/546) | `8646d7d80cc8a1f4841c2733e3ba7c0e65d13d9a` | Stage checked turn-57 discovery and research continuation |
| [#548](https://github.com/diegoami/totengine/pull/548) | [#547](https://github.com/diegoami/totengine/pull/547) | `6c9de19a45dd5ac43ed52213ba6f52b5b9583004` | Stage the checked turn-57 opening after research |
| [#549](https://github.com/diegoami/totengine/pull/549) | [#548](https://github.com/diegoami/totengine/pull/548) | `d94eb56fbfd188a147fa01508ed2e22163676e9d` | Stage the checked turn-57 western stack transfer |
| [#550](https://github.com/diegoami/totengine/pull/550) | [#549](https://github.com/diegoami/totengine/pull/549) | `edf7c271d988cdc61b6208d65e152a6df1733975` | Stage the checked turn-57 civ-7 founding |
| [#551](https://github.com/diegoami/totengine/pull/551) | [#550](https://github.com/diegoami/totengine/pull/550) | `bf22a7f0e4e767bc4881ea2033af0db62abcbb3e` | Stage the checked turn-57 movement exhaustion |
| [#552](https://github.com/diegoami/totengine/pull/552) | [#551](https://github.com/diegoami/totengine/pull/551) | `5fd9f28dd4dde09d81cab62d51fbc8d355710810` | Stage the checked turn-58 annual movement refresh |
| [#553](https://github.com/diegoami/totengine/pull/553) | [#552](https://github.com/diegoami/totengine/pull/552) | `5ec16fd07f9672d82d15255e503187cb1555e4bd` | Stage the checked turn-58 civ-2 stack arrival |
| [#554](https://github.com/diegoami/totengine/pull/554) | [#553](https://github.com/diegoami/totengine/pull/553) | `8854af5fb10bbe1442d3a2eed4fd8be1403e0f0d` | Stage the checked turn-58 human opening |
| [#555](https://github.com/diegoami/totengine/pull/555) | [#554](https://github.com/diegoami/totengine/pull/554) | `fe6e155de3429f267f4a0a484afec38623cf4449` | Stage the checked turn-58 civ-5 city entry |
| [#556](https://github.com/diegoami/totengine/pull/556) | [#555](https://github.com/diegoami/totengine/pull/555) | `2517edeec6c6db6c02c4d1acfeb0ed01db000dd6` | Stage the checked turn-58 civ-7 stack arrival |
| [#557](https://github.com/diegoami/totengine/pull/557) | [#556](https://github.com/diegoami/totengine/pull/556) | `94f347b48fcbda99990074d8f7cbbcd8f60045a9` | Stage the checked turn-59 annual movement refresh |
| [#558](https://github.com/diegoami/totengine/pull/558) | [#557](https://github.com/diegoami/totengine/pull/557) | `9e08115e83376cde141d47393527f59049c2c2ad` | Stage the checked turn-59 civ-2 founding |
| [#571](https://github.com/diegoami/totengine/pull/571) | [#558](https://github.com/diegoami/totengine/pull/558) | `d3090b8d8a9d57ed80d948f6802ee568f2d6cb34` | Stage the checked turn-59 human opening |
| [#572](https://github.com/diegoami/totengine/pull/572) | [#571](https://github.com/diegoami/totengine/pull/571) | `6d55a98b6ef9a5b8cea90b0838d2a2291da14632` | Stage the checked turn-59 civ-5 movement exhaustion |
| [#573](https://github.com/diegoami/totengine/pull/573) | [#572](https://github.com/diegoami/totengine/pull/572) | `a25dc4eba0ca4879f8534ab94c8e3686d716023b` | Stage the checked turn-59 civ-6 founding |
| [#574](https://github.com/diegoami/totengine/pull/574) | [#573](https://github.com/diegoami/totengine/pull/573) | `14c5f70686ff20ab8e0748ef4f80f528fdcce86f` | Stage the checked turn-59 civ-7 stack arrival |
| [#575](https://github.com/diegoami/totengine/pull/575) | [#574](https://github.com/diegoami/totengine/pull/574) | `f7760c9cf577e225622812297fe8f48931a07c21` | Stage the checked turn-60 annual movement refresh |
| [#576](https://github.com/diegoami/totengine/pull/576) | [#575](https://github.com/diegoami/totengine/pull/575) | `4f5fc197abb11f2310f7de2957f32c0935fe9312` | Stage the checked turn-60 civ-2 city entry |
| [#577](https://github.com/diegoami/totengine/pull/577) | [#576](https://github.com/diegoami/totengine/pull/576) | `3102a89bd37a2a7f7dc88bd4ff2838d29fb1e776` | Stage the checked turn-60 human opening |
| [#578](https://github.com/diegoami/totengine/pull/578) | [#577](https://github.com/diegoami/totengine/pull/577) | `a4160efa21816c3477036ffa78f7135a8b85f227` | Stage the checked turn-60 civ-5 westward join |
| [#579](https://github.com/diegoami/totengine/pull/579) | [#578](https://github.com/diegoami/totengine/pull/578) | `06eb5bac32550b0d5796955921265a3abeec8ab5` | Stage the checked turn-60 civ-6 city entry |
| [#580](https://github.com/diegoami/totengine/pull/580) | [#579](https://github.com/diegoami/totengine/pull/579) | `f1acca54378edc3a47f07ea71830deaf26179655` | Stage the checked turn-60 civ-7 city entry |
| [#581](https://github.com/diegoami/totengine/pull/581) | [#580](https://github.com/diegoami/totengine/pull/580) | `cc28d6c88ff4f0ee76d6b05364768297b54ec681` | Stage the checked turn-60 civ-7 stack arrival |
| [#582](https://github.com/diegoami/totengine/pull/582) | [#581](https://github.com/diegoami/totengine/pull/581) | `2b753d8f20f6dab33853adb9b7ba33fe0194bede` | Stage the checked turn-61 annual movement refresh |
| [#583](https://github.com/diegoami/totengine/pull/583) | [#582](https://github.com/diegoami/totengine/pull/582) | `77ad81c5bb9c86c7aa62382577e4f3bdf9dcfddb` | Stage the checked turn-61 civ-2 city entry |
| [#584](https://github.com/diegoami/totengine/pull/584) | [#583](https://github.com/diegoami/totengine/pull/583) | `30e84d1180b616f4dc775e6933dede1822f72e7a` | Stage the checked Turn 61 human opening |
| [#585](https://github.com/diegoami/totengine/pull/585) | [#584](https://github.com/diegoami/totengine/pull/584) | `1451b64df939a0a2b03024ebfb0fc98e48277fb0` | Stage the checked Turn 61 civ-5 founding |
| [#586](https://github.com/diegoami/totengine/pull/586) | [#585](https://github.com/diegoami/totengine/pull/585) | `0ed12db8841ca105f7386466782149c12b72aaf7` | Stage the checked Turn 61 civ-5 eastward join |
| [#587](https://github.com/diegoami/totengine/pull/587) | [#586](https://github.com/diegoami/totengine/pull/586) | `12e7ff61a3edd8a6763b2298b91a75e3f133ea42` | Stage the checked Turn 61 civ-7 westward refusal |
| [#588](https://github.com/diegoami/totengine/pull/588) | [#587](https://github.com/diegoami/totengine/pull/587) | `2087dda23508ce45891b4f5236f93110f1d52225` | Stage the checked Turn 61 civ-7 eastward transfer |
| [#589](https://github.com/diegoami/totengine/pull/589) | [#588](https://github.com/diegoami/totengine/pull/588) | `5e10e44db07cb268b7833208565b743767febd59` | Stage the checked Turn 61 civ-7 eastward refusal |
| [#590](https://github.com/diegoami/totengine/pull/590) | [#589](https://github.com/diegoami/totengine/pull/589) | `8a9d3b226e060521ead27dac0323ef48de79a233` | Stage the checked Turn 62 annual refresh |
| [#591](https://github.com/diegoami/totengine/pull/591) | [#590](https://github.com/diegoami/totengine/pull/590) | `cb690260ef6647768167eea398e077cb7d12c0f3` | Stage the checked Turn 62 civ-2 southwestward stack arrival |
| [#592](https://github.com/diegoami/totengine/pull/592) | [#591](https://github.com/diegoami/totengine/pull/591) | `3bae3779b96ddff79aa3a19403e22b36bff5c528` | Stage the checked Turn 62 human opening |
| [#593](https://github.com/diegoami/totengine/pull/593) | [#592](https://github.com/diegoami/totengine/pull/592) | `aa2d1c1db1b6852be2c1a61416f8409854416860` | Stage the checked Turn 62 civ-5 northeastward join |
| [#594](https://github.com/diegoami/totengine/pull/594) | [#593](https://github.com/diegoami/totengine/pull/593) | `bb4365a599832baf2145d15627542c1f8167ac2c` | Stage the checked Turn 62 civ-7 westward transfer |
| [#595](https://github.com/diegoami/totengine/pull/595) | [#594](https://github.com/diegoami/totengine/pull/594) | `6a78c891e1846602d1fb5aa27b4afaed62818966` | Stage the checked Turn 62 civ-7 westward refusal |
| [#596](https://github.com/diegoami/totengine/pull/596) | [#595](https://github.com/diegoami/totengine/pull/595) | `4a837cc4402cf4d7190b987b3e705a8ad7c77896` | Stage the checked Turn 62 civ-7 eastward transfer |
| [#597](https://github.com/diegoami/totengine/pull/597) | [#596](https://github.com/diegoami/totengine/pull/596) | `4b4f449995ee3df70c69dfd98aa982dd7277a592` | Stage the checked Turn 63 annual refresh |
| [#598](https://github.com/diegoami/totengine/pull/598) | [#597](https://github.com/diegoami/totengine/pull/597) | `0ed1c6449435d3b285125ed1c72440c0a47473b9` | Stage the checked Turn 63 civ-2 southward stack arrival |
| [#599](https://github.com/diegoami/totengine/pull/599) | [#598](https://github.com/diegoami/totengine/pull/598) | `114664e5cd1cecd9b815b70f380d206f23fd7e1f` | Stage the checked Turn 63 human opening |
| [#600](https://github.com/diegoami/totengine/pull/600) | [#599](https://github.com/diegoami/totengine/pull/599) | `557a87952e973189c6876f0eb98bb326c8492988` | Stage the checked Turn 63 civ-5 northward join |
| [#601](https://github.com/diegoami/totengine/pull/601) | [#600](https://github.com/diegoami/totengine/pull/600) | `cabe9e60fb3d1d00acf5a766420430aa0cd26821` | Stage the checked Turn 63 civ-6 northward city entry |
| [#602](https://github.com/diegoami/totengine/pull/602) | [#601](https://github.com/diegoami/totengine/pull/601) | `cca64984829ad889d0cdbb8c7dc485f9016cc164` | Stage the checked Turn 63 civ-6 founding |
| [#603](https://github.com/diegoami/totengine/pull/603) | [#602](https://github.com/diegoami/totengine/pull/602) | `6616cab62a498477009bcef0ba3232975f94b5d9` | Stage the checked Turn 64 annual naval landing |
| [#604](https://github.com/diegoami/totengine/pull/604) | [#603](https://github.com/diegoami/totengine/pull/603) | `6888b18457401c5475e7c90a087d1064d83a63cc` | Stage the checked Turn 64 human opening |
| [#605](https://github.com/diegoami/totengine/pull/605) | [#604](https://github.com/diegoami/totengine/pull/604) | `bfb7e86149a0e5d9002f8893c6b674a6a1b314ab` | Stage the checked Turn 64 civ-5 northeastward exhaustion |
| [#606](https://github.com/diegoami/totengine/pull/606) | [#605](https://github.com/diegoami/totengine/pull/605) | `f74f61f3e43a8933582e12ab28f389bf17824d79` | Stage the checked Turn 65 annual refresh |
| [#607](https://github.com/diegoami/totengine/pull/607) | [#606](https://github.com/diegoami/totengine/pull/606) | `93d1a1c6b03edd90ac4367e38b05bf5e77cf6e39` | Stage the checked Turn 65 human opening |
| [#608](https://github.com/diegoami/totengine/pull/608) | [#607](https://github.com/diegoami/totengine/pull/607) | `4a023c02c7be060b68fd056dfeaddb2bea6b63e3` | Stage the checked Turn 65 civ-5 northeastward join |

Other open M17-related PRs against main:

| PR | Base | Exact head | Slice |
| --- | --- | --- | --- |
| [#353](https://github.com/diegoami/totengine/pull/353) | `main` | `f056a65e61acb8690693e820a42ee891604356c6` | Handover: milestone 17 state, Windows build recipe, merge lessons |
| [#377](https://github.com/diegoami/totengine/pull/377) | `main` | `5a85886c3009180722d6b4c70eb5839fc12161fb` | Finish Original SAV inspection and recovery follow-ups |

The owner-approved #352 and #355–#358 merges are on main at `47b1f5b`.
That tree matches independently reviewed #358 head `4860090`. #354's Original
victory event was already merged. Independently reviewed #359 and #360 are
now merged at main `9856d3f`; #361's reviewed saved-view integration is merged
at `09b3088`. Observation/city-memory kernels remain separate building blocks.
#362's snapshot record and normalization slice is merged at `607ea9e` after
independent AGREE on `4435cee`. Main matches the reviewed tree.
#363's reference dependency capture is independently approved and merged at
`f15092a`, exactly the reviewed `46164cd` tree.
#364's phase evidence is merged at `34cd97d`, exactly the independently
reviewed `4ba7d66` tree.

| Planned slice | Implemented foundation | Remaining before faithful entry |
| --- | --- | --- |
| 1. Saved phase | #352 maps saved round fields. Separate native loader/round/science kernels and a conservative context checker now retain 2,395 native cases, including a pinned prefix through human preparation to unit setup, with no replaced callees. | Bind the checker to an admitted recipe; complete the unit-setup/input and pending-choice boundary. The measured prefix does not establish full modal timing. |
| 2. Snapshot without a fresh turn | Saved spent movement is retained; initial city stores/treasury are not advanced. A separate read-only record checker validates live references/occupancy/stack state; raw-field/full-world measurements establish movement-only differences for the pinned schema-2 start. | Bind these checks to the admitted recipe, finish phase/pending-state and dependency checks; the 3,129-byte post-city tail is not admitted by this record check. |
| 3. Saved human knowledge | #356 projects 59 explored tiles, four unit slots and city 5 size 2; the saved-view branch wires that projection into the actual session/view and schema-2 replay, without an initial reveal. | Verify/activate an admitted knowledge/continuation recipe. The new recipe is still experimental: choosing research on this candidate starts engine observation with 60 tiles. Do not relabel this normalization faithful without satisfying the frozen predicates. |
| 4. Original Events | #354 implements futuretech equality, compound RANDOMTURN, terminal ENDGAME and a disclosed AVI/ending-screen omission policy. | Verify the admitted dependency set and initializer preserve the exact supported event input/state/timing; retain the disclosed presentation policy. |
| 5. Import initializer | #355's format 3 seals snapshot/dependencies, phase, memory/world/event assertions and engine policy/seed/RNG assertions; schema 2 adds a separate experimental saved-initial-view recipe. A separate first-set dependency capture checks all twelve known Original inputs and retains immutable raw/parsed/decoded values plus SHA-256 identities. Both clients preserve the captured input locally on explicit checkpoint save. | Bind the record and dependency predicates to an admitted profile/recipe and restore path without changing existing formats/recipes; finish phase/knowledge admission. |
| 6. #198 faithful entry | Shared experimental preflight binds the displayed inputs to confirmation. Changed saves, resolved dependencies, or Lua presence require a new selection. Both clients also expose the shared Original inspection checks in a read-only picker. Both routes suspend opponent work and restore the previous scheduling state on exit. | Enable a distinct playable Open ToT save/scenario route after admission, cover its positive and failure paths, and obtain owner acceptance on both clients. |

## Next integration

Run the preparation checks together with
`totctl inspect-original-save "$CIVTOT_HOME" Original/Ph_Auto2.SAV`.
The command captures the reference dependencies, checks record relationships
and saved phase, and projects the saved human view from that capture. Its
schema-2 JSON includes the post-city byte count and the event trailer extents.
The same checks drive **Inspect ToT save / scenario** on both clients. The
inspection shows the selected human's saved view counts and the matching
reference evidence or the input error. It leaves the game and saves intact.
The trailer check expects the measured plain single-player prefix and `EVNT`
marker. It uses a 64-record inspection budget and checks string termination
and EOF. Unknown or malformed inputs return an error with the failing check.
The CLI also bounds the signed count in the 340-byte history block before
`EVNT`. The pinned save has zero entries. Native append and reset checks
establish the layout and 12-entry capacity.
For a well-framed trailer, `victory_event` reports whether the measured rule
fields and embedded strings match the installed event block. A matching
definition includes the two halves' saved active and spent marks separately.
A difference produces a diagnostic within the report. Embedded text remains
private.
The `native_resume_trace` report binds the measured startup observations
to the SHA-256 of the captured save and Rules.txt. A different save
can pass record checks and still show a fixture mismatch. An exact match
includes the post-event loader and Rules refresh through the prepared
same-mode return, the first input poll and an idle iteration.
`playable_import` remains false while event field semantics, pending-state,
and knowledge continuation checks are open.

Merged #361 implements the stored initial human projection and
schema-2 checkpoint recipe in the experimental path. Its initial view, polling,
remembered foreign size, hidden-unit gates and checkpoint restoration are
tested; its subsequent engine observation is explicitly disclosed. The older
schema-1 checkpoint remains byte-identical to reviewed main on the authored
legacy fixture.

The [snapshot slice](import-snapshot-validation.md) now supplies conservative
record preparation and a reproducible normalization measurement, without
changing the experimental constructors or restore. The pinned save's 38 unit
slots include one deleted slot; all 37 live units and ten live cities pass.
All non-movement booted world fields compare exactly and both RNG draw counts
remain zero. This closes a measured part of slice 2, not the admission gate.

The independent [stock dependency slice](import-stock-dependencies.md) provides
an immutable capture of the selected save and the known twelve-file Original
dependency set, without root/demo/GIF fallback or ignored Lua. All selected
bytes are bound by SHA-256; the resulting 145-sprite shared atlas matches the
current Original adapter. Revalidation rejects changed/missing/ambiguous inputs.
The CLI and both client inspection routes use the capture. The playable
experimental route still uses its existing dependency resolution.

The [phase-boundary slice](import-phase-boundaries.md) verifies the resumed
human-preparation branch and reaches native unit setup on the pinned input.
The saved active-unit slot is cleared to -1; civ/unit/city records and research
are retained. Native accumulation requires positive science before an empty
project can reach selection. This extends the earlier static research decode
with executable boundary evidence, not a complete live prompt-timing claim.
The current experimental load-time Research prompt remains its recorded policy.
The [unit-selection trace](evidence/import-unit-setup.json) follows the
resumed branch past unit setup in a prepared display context. It reaches the
selected or exhausted branch with research and live records intact. Modal
and input-loop timing remain open.
The [input handoff trace](evidence/import-input-handoff.json) measures the
pinned selected unit's native observation loops. They leave all 59 explored
tiles and saved human memory intact. The trace reaches the first
`PeekMessageA` instruction with both native observation calls executed and
display helpers substituted. Separate controls also reach that instruction
in unit mode and viewing mode.
A controlled empty queue returns each path to the next general poll with
its selected slot, display mode, research and live records intact.

The [pinned observation vectors](evidence/import-pinned-observation.txt)
compare the raw changes from four own unit slots at their saved positions and
four controlled adjacent positions. Existing Rust observation matches every
tile and cache delta without changing unit or city records. The controlled
inputs update occupancy and ownership before executing the observation loop.
This isolates observation from movement and stops before notification
processing with active contacts disabled.

The [first accepted orders](evidence/import-first-order.json) extend the
prepared input witness through native W, Space and a northwest move. Research
stays empty throughout the callbacks. The move reaches (62, 4), spending 6
against an allowance of 3 and observing one new tile. The saved-knowledge
kernel reproduces its raw deltas after matching occupancy and ownership;
the current engine move still exposes one extra tile near Madrid. The pinned
comparison is available from `inspect-original-save` by input identity.

The checker now executes this land step in a temporary engine world. It
uses the saved movement budget and transfers the new position and occupancy
to the stack-reset and observation kernels. The `saved_land_step` inspection
result matches the position, zero movement left, all four tile byte changes
and both remembered cache changes. The move adds only the one native tile.
Occupied tiles, cities, huts and other unverified move contexts do not enter
this comparison path. It produces no live session or checkpoint.

The [native city science trace](evidence/import-city-science-entry.json) runs
the saved player's only city in isolation. It computes zero science and
returns with the empty project. Supplying one point at the same call boundary
reaches selection or the adviser, according to the advice preference. This
supports keeping the clean prepared entry free of a forced research prompt;
later round and modal timing remain open.

The [round handoff trace](evidence/import-round-handoff.json) feeds one
synthetic Enter into the prepared viewing control after exhausting the
player's four units. The saved options leave civ 4 at the next poll.
With preference bit `0x40` clear, native execution clears the resume civ
and reaches civ 5's first city phase on the same turn. The selected-unit
trace reaches the same boundary under the saved preferences by issuing
four Space orders against the saved movement budgets. This makes the
scheduling difference explicit: native turn-start city work precedes a
subsequent civ's orders, while the current engine policy batches the
cities at round close. The single-civ engine city pass is reusable for a
future admitted scheduler.

The explicit [staged engine recipe](import-initializer.md#experimental-staged-round)
now runs civ 5's city pass before its first AI order from the pinned save.
The inspector verifies replay on both sides of that boundary. A separate
install-backed test continues to the next human turn, where the city has
been processed and the empty project still has zero science. The recipe
keeps engine observation and atomic city passes. Native dialog timing and
ongoing saved knowledge remain open.

The [saved-movement recipe](import-initializer.md#experimental-saved-movement)
runs the checked land step as a replayable human order. The pinned move
shows one new tile and preserves the hidden tile near Madrid. The inspector
reports this separately from the read-only raw-map comparison and the staged
round check. Checkpoint replay also covers a second supported move, the
four Skip orders without a map reveal, and the explicit End Turn handoff.
The saved projection lasts through the handoff until the first engine city
pass or round close.

The [city-view recipe](import-initializer.md#experimental-saved-view-during-city-work)
preserves the human projection through the tested opponent city work item.
The native trace reaches production selection after civ 5 creates an
unseen unit, with the human's 59 tiles and remembered knowledge intact.
The inspector exercises the guarded engine pass and restores its
checkpoint. The first engine production order retains that view.
Opponent moves and other unverified orders switch to engine observation.
The same probe now measures the first engine spatial order as a direct
native move into the unseen stack at (43, 37). Native human knowledge
stays at 59 tiles. The earlier engine fallback reached 60 on that order.
The new [opponent-stack recipe](import-initializer.md#experimental-opponent-stack-movement)
keeps 59 tiles on the same command, appends the mover in native stack order
and replays the result. The next move to empty land at (41, 37) also
retains the saved view in native and engine checks. Slot 19 then detaches
from the middle of the unseen city stack for (42, 36), relinking the
remaining units in both cases. A move that changes the measured human projection
or lies outside the supported stack context uses staged engine observation.

The [opponent-combat recipe](import-initializer.md#experimental-unseen-opponent-combat)
now stages the next measured unseen attack. With a complete Rules refresh,
the native seed-7 control wins in place and leaves the human's 59 tiles
and memory unchanged. The engine replay matches its combat CRT state and
restores across the same order. The test also confirms that an immediate
battle event uses the existing engine path with its full RNG and effects.
The same recipe now reaches the following unseen field stack, where slot
4 joins slot 7 and the saved player still sees 59 tiles. Nine native
controls establish how the routes on both tiles affect the cost.
The engine now exhausts the Settler's movement on the actual field-stack
step, matching the native refusal of its next move. The checked move into
the friendly city at (8, 46) spends one third from the road, links slot 7
ahead of slot 24, and retains the 59-tile human view in both native and
engine replay. Controls vary the Warrior's attack and the two route
flags. The next Warrior leaves the city for the field stack and leads
its stack there. The replay matches the one-third cost and keeps 59
tiles. The Warrior's following attempt to enter a forest rolls against
the two movement thirds left. The pinned sequence exhausts the Warrior
in place, preserves the field stack and view, and replays its CRT state.
Controlled native and engine seeds check both outcomes. The next Warrior
also exhausts its movement on a road while trying to enter a mountain
alone. That attempt uses the same checkpointed CRT and retains the 59-tile
view. The Phalanx follows onto a road from a tile without one and
exhausts its movement at the normal terrain cost. The engine replay
now preserves the saved projection through the final opponent order
in round 43. The [prepared annual update](evidence/import-round-close.json)
advances to 44 with the same 59 explored tiles, remembered improvements,
and two CRT draws as the guarded engine replay. The engine retains the
view only when the round leaves observation inputs intact and applies no
macro or barbarian arrival. The pinned engine replay retains the saved
projection through the remaining opponent work and the quiet turn-44
human city pass. The native probe reaches its first input poll with the
same 59 tiles, an empty research project, and unit slot 18 selected.
The engine synchronizes the four own units' movement budgets in its
deferred per-civ pass. Independent Skip and northwest probes at that
handoff match saved movement expenditure and observation. Skip retains
59 tiles. The northwest move adds the one native tile. Both replay from
checkpoints. The guarded initial-focus function matches the native
selection at all 2,000 prepared map anchors, including slot 18 at
(51, 9). A [saved viewport probe](evidence/import-saved-viewport.json)
binds the resume anchor to signed words at post-city offsets 63 and 65.
The saved (61, 5) anchor selects slot 9 and preserves all 59 tiles.
The zero-anchor preparation used by earlier controls selects slot 6.
The inspector compares both cases against one captured session.
`totctl prepare-original-replay` writes an experimental engine checkpoint
and an adjacent private input snapshot only after the captured save passes
the checked replay. The shared desktop and browser Load path restores the
sealed reference resources and starts a pristine checkpoint at the saved
viewport. At the next human turn it uses the last inspected tile as the
anchor for the guarded selector. The checked Skip path follows the native
sequence 9, 6, 26, 18 from the saved viewport and returns to slot 18 on
turn 44. The [native Wait witness](evidence/import-wait.json) now checks
the deferred flag through Wait cycling, a unit-table write and read, and
the mixed Skip sequence. The checked engine records Wait in its
checkpoint journal and restores the next focus without spending
movement. The shared client uses this for the experimental replay.
A Wait followed by an exhausted northwest Move keeps slot 9 deferred
and selects slot 26, matching the native selector and restoring the
same focus from the checkpoint. Wider unit cycling contexts, faithful
client admission, wider combat and pending choices remain open.

The [event trailer trace](evidence/import-event-tail.json) locates the final
1,276 bytes of the pinned save after 1,853 bytes of earlier reads. The probe
traces the prefix reads from the city table to the event marker and verifies
that a truncated final prefix block reaches the native error branch. The native
reader consumes two event records and 15 strings. It sets the round-start
flag, and the normal resumed-civ guard skips dispatch. The 15 embedded
strings also match the pinned event file after trimming trailing spaces and
tabs from its TEXT lines. A [writer and reader probe](evidence/import-event-state.json)
shows that the active and spent bits survive the event-section write and read.
Neither mark is set in the pinned save. The separate native game-start
selector preserves both records and dispatches neither victory trigger.
An explicit SCENARIOLOADED control reaches the dispatcher boundary.
The native round guard preserves both records on resume and clears only
active marks for these non-Continuous records when starting a fresh round.
The composed pending-choice probe verifies that a supplied active or
spent mark survives the loader, Rules refresh and first input poll.
The pinned event records arrive with both marks clear. The inspector
checks that they can initialize the engine's pristine event state.
Checkpoint preparation rejects marked records rather than starting them
clean. Reconstruction of a running native macro state remains open.

The [pending-choice probe](evidence/import-pending-choice.json) carries
the prepared event-loaded state through the stock Rules refresh and
caller preferences into the first input poll. The inspector verifies
that the exact pinned capture and the checked engine session both have
no pending choice at that boundary. Controls with stored research
progress or Anarchy still reach native input. Experimental checkpoint
preparation requires the pinned pending-choice check and rejects those
modified captures. The shared inspection screen shows the pending-choice
and event-initialization results, including reasons for failed checks.

A [native rates commit probe](evidence/import-saved-rates.json)
executes the commit and city-refresh fragment for three legal choices.
The native path preserves the full tile array and remembered improvements.
The checked replay now preserves the same saved view across a rate
change. The inspector checks the rate pairs and restores each checkpoint.
The [native production commit](evidence/import-saved-production.json)
also retains the map and remembered improvements for a no-op and a
switch from item 3 to item -42. The latter keeps six of twelve shields.
The checked quoted-production order preserves that view and replays
with the same build item and shield box. The [native city worker
editor](evidence/import-saved-citizens.json) removes a worker, returns it
to the tile, then reallocates from the center tile. The native city
totals refresh preserves the saved map and remembered improvements.
The checked replay follows the three edits and restores each resulting
checkpoint.

The [native production purchase](evidence/import-saved-purchase.json)
costs 19 gold for city 5's current item, lowers the treasury from 25
to 6, raises the shield box from 12 to 20, and rebases the switch
budget. A treasury of 18 gold leaves the build and treasury unchanged.
Both native controls preserve the saved map and remembered improvements.
The checked replay verifies the purchase and restores its resulting
checkpoint.

The [prepared native human production case](evidence/import-human-city-birth.json)
applies the measured worker removal and paid production state to the
witnessed turn-44 boundary. Native city work produces a Phalanx in
slot 22, consumes the shield box, and keeps the map and remembered
improvements through the first input poll. Chromium and Linux SDL
produce identical checked engine checkpoints after the same worker
edit and purchase, after reload, and after advancing to turn 44. Schema 8 now preserves
the original 59-tile view through the supported human unit birth by
checking the staged snapshot with the native observation kernel. The
native production trace also confirms the shield reset for two starting
balances. Schema 8 clears the box at the supported birth. The engine
uses slot 38, and the inspector reports the difference from the prepared
native slot 22. Schema 7 replays its 60-tile view and two-shield surplus.
The native selector still chooses the same slots when the prepared
two-unit city stack is reversed. The checked turn handoff selects among
coherent own city pairs and uses the native distance and slot ordering.
The inspector verifies five anchors before and after replay.

The [native city-stack order witness](evidence/import-human-city-stack-orders.json)
restarts from the prepared production handoff for each input. Wait
on either member defers it and activates the other with the same view.
Northwest movement of either member spends six thirds, detaches it
from the city pair and leaves 59 explored tiles. It changes the
destination's remembered improvements. Native Skip exhausts either
actor while leaving the stack linked and knowledge intact. Checked
replay stages these orders for either member and matches the native
map and memory deltas. The inspector checks the resulting views and
reloads all six cases.

The [prepared city re-entry witness](evidence/import-human-city-stack-returns.json)
resets the departing actor's spent movement and drives it southeast
into the occupied city. Both actors spend six thirds, become the head
of the pair, and leave 59 explored tiles. Native clears the unit marker
on the field tile in the map and remembered array. The next runtime
work covers re-entry on a supported budget.

The [prepared opponent contact witness](evidence/import-opponent-contact.json)
uses the civ 5 to civ 6 pair that stops checked observation during
turn 44. The checked engine has zero treaty words in both directions
before that move. Native first contact sets both words to `0x4401`
and reaches the first advance grant, advance 39 from civ 6 to civ 5,
with the human map and remembered improvements intact through that
boundary. An already-known encounter can return after updating only
treaty words, or can reach a grant on a trade turn. The full prepared
controls reach return with both words set to `0x4405` and the human
view intact. The native exchange draws from the CRT nine times. With
the engine's pre-contact CRT state, the prepared native exchange
grants 39 and 46. The nine stock native base scores match the checked
engine at the contact boundary. Checked schema 9 now retains saved
observation through the measured encounter. The next civ-5 order attacks
the occupied city at (48, 28), outside the checked field-combat scope.
The turn-45 view still reaches engine observation at that boundary.

The [prepared occupied-city attack](evidence/import-opponent-city-combat.json)
uses the outgoing CRT and treaty from the contact witness. Native removes
the defender and the size-one city while the attacker stays at (46, 28).
The closed-panel control reaches callback return with 59 human
explored tiles and clears the destroyed city's occupancy bit at
viewer-memory index 1144. The first city-panel font boundary precedes
that memory write. Checked schema 10 now traverses the attack and
restores its resulting checkpoint. The next saved-view fallback on the
same route was civ 6 moving into (27, 13). The [native hut
witness](evidence/import-opponent-hut.json) confirms that this move
grants advance 1 and retains the saved map. Checked schema 11 now
stages that reward. The next boundary was the civ-7 armed arrival
from (9, 45) into the friendly field stack at (9, 47). The
[native witness](evidence/import-opponent-armed-stack.json) and
schema 12 put the armed unit at the head with the same saved view.
The checked route reaches turn 45 with all 59 tiles and supports
the player's return into the occupied city on the refreshed budget.
The inspector replays a checkpoint from after that return.

Schema 13 retains the saved view through the next armed arrival
at (9, 49) and the native between-trade-turn encounter between civs
2 and 5. The checked route reaches turn 46 with 59 explored tiles.
The inspector exercises another city departure and restores that
checkpoint. The [prepared native refusal controls](evidence/import-opponent-zone.json)
then establish the two witnessed approaches to the same field square as
refused movement. The reverse-approach control exhausts the mover
and resets its private refusal byte on attempt 20. Checked schema 14
retains that behavior and advances to turn 47 with all 59 tiles. The
inspector checks the city return and another restore. Faithful entry
and broader continuation remain open.

Schema 15 adds the [turn-47 hidden founding witness](evidence/import-opponent-founding.json).
The checked opponents consume their settlers and create cities in slots 9
and 10. Measured occupancy, site and fertility changes preserve the 59-tile
human view. The hidden cities use engine policy for labels, identities,
workers and production. The inspector replays both founding boundaries.

Schema 16 mirrors refreshed movement in civ 7's turn-47 city pass
and keeps the saved view through the [westward stack arrival](evidence/import-opponent-armed-stack.json).
The native callback puts the warrior at the head and charges six thirds.
The checked human map still has 59 explored tiles at that checkpoint.
The next annual update remains outside the saved-view route.

Schema 17 adds the [hidden naval arrival](evidence/import-naval-arrival.json)
at the turn-48 annual boundary. It retains 59 explored tiles and replays
the engine-allocated stack with the measured tile occupancy and barbarian
visibility writes. Civ 2's subsequent move to (64, 36) still falls back
before the human input poll.

Schema 18 retains the distant naval stack while reproducing the native
settler movement to (64, 36). The checked route reaches the human's
turn-48 input with the 59-tile map and replays the departure from the
occupied city. This remains an experimental route.

Schema 19 tests an alternate route that ends every turn without buying
or moving a unit. The same naval arrival reuses a different set of
records. Checked allocation retains the 59-tile map through turn 48,
and the required research project can be chosen and reloaded without
refreshing the saved view.

The alternate route now extends through the researched turn-48 close into
the turn-49 human round. Civ 6 moves unit slot 1 (type 15) south from
(27, 15) into its own empty size-one city in slot 10 at (27, 17) while a
settler stays behind on the origin tile. The [native empty-city
witness](evidence/import-opponent-empty-city.json) reuses the measured
second founding to create the city, then measures the movement callback
through return: the mover becomes the city stack head at a cost of three
thirds with a southward direction byte, the resident settler becomes the
origin head, the destination occupancy byte gains the unit bit, the
scout's own explored bits cover the four arrival neighbours, civ 6's
runtime memory marks both tiles, and the human viewer's explored tiles
and memory are untouched. The checked engine stages this context in
`crates/engine/src/scenario/opponent_stack.rs`; the human enters turn 49
with all 59 tiles, and the next fallback is the contact below.

### Next continuation case

On the same route, the turn-49 close now stages through civ 2's whole
pass: the eastward exchange approach, the trade-turn contact, and the
following zone-of-control refusal, all with the human's 59 tiles
retained (docs/evidence/import-opponent-trade-contact.json). The
exchange grants `[2←39, 5←20]` over three CRT draws
(`0x366e70f4 → 0x135a6199`) with the treaty words unchanged at `0x405`,
and the refusal bumps the mover's private byte to one without spending
movement. Two findings came out of the measurement:

- The first turn-49 measurement read the leader-modifier table as
  zeroed during play, and the engine's Rules-derived modifier
  (leader 1 = 1) was the whole base-value swap for advances 39/47, so
  the staged contact evaluates its two `ValueContext`s with modifier
  zero. That live-zero reading is now a **retracted initial
  interpretation** (#431): the prepared-save driver starts from zeroed
  emulation memory, so its zero readings were harness defaults; the
  nonzero control shows the measured play paths leave a preloaded
  table untouched. The staged contact remains pinned to the
  harness-measured context, and whether the loaded game presents Rules
  modifiers or something else - the staging basis question - stays an
  open owner decision. The research-side follow-up check
  (`tools/research_trait_live_check.py`,
  `docs/evidence/import-research-trait-live.json`, evidence README
  §Leader-trait slot sensitivity) keeps the two established facts: the
  trait slot moves 56-73 of 100 advance scores (zero vs Rules modifier,
  direct comparisons), and the observed play paths leave a preloaded
  nonzero table untouched. Where a real session's table values come
  from (boot-time Rules population versus save restoration) needs a
  true boot-path measurement; no engine change is implied by the
  evidence.
- The zone refusal extends the pinned `zone_case` table with the
  turn-49 tuple; the destination terrain moved into each case's witness
  tuple (the turn-49 square is terrain 5).

Civ 5's pass then staged its fortified unit's empty-city approach —
slot 19 (type 2, alone, spent 3, orders 2, CRT `0x135a6199`) stepping
south from (44, 40) into its own size-one city 9 at (44, 42) is
**refused natively** (the mover keeps position and movement, gains the
done marker `raw6` 0→64 and one refusal byte, tiles/CRT/human view
untouched). The engine's re-orders replay the refusal, and the measured
trajectory runs to attempt 20, which **resets the private byte without
exhausting the fortified unit** (unlike the zone class, the mover keeps
its remaining movement); the cycle then restarts. Civ 5's new city-9
build **slot 41** (type 15, id 59, alone, moves_left 1, spent 5, CRT
`0x135a6199`) joins the fortified unit at (44, 40) through the
partial-movement chance roll: the witnessed draw admits the overspent
move at the full three-thirds cost (spent 5→8), the newcomer becomes
stack head (next 19, resident prev 41), the vacated origin keeps a
transient occupancy mark in the live game — the knowledge kernel
validates whole-map coherence, so the staged save carries the cleared
bit (native clears the transient at its next refresh) — and the CRT
advances to `0xeccf1df8` (one MSVC step, verified). Civ 7's new build
**slot 42** (type 15, id 60, alone, moves_left 5, CRT `0xeccf1df8`)
steps northeast onto the road tile at (14, 42) holding slot 33: the pair
stays **self-linked** in the native records (no link writes at all), the
spent byte takes the one-third road cost, and the CRT is untouched. The
staged checkpoint links that pair with the newcomer as head — a declared
normalization, because the knowledge kernel requires one coherent chain
per tile while native's own observation tolerates the independent
heads. The exchange approach also gained its previously missed
spent/direction writes through the partial-movement path (remaining ==
allowance draws nothing). All measured moves live in
`docs/evidence/import-opponent-trade-contact.json`.

The route now plays through civ 2's, civ 5's, civ 6's, and civ 7's whole
turn-49 passes with all 59 human tiles retained, and — after the
turn-50 founding was witnessed and staged — into civ 2's turn-50 pass.

The turn-50 boundary took three readings to get right. The first
checksum-mismatch read was wrong (the fallback's order line is the
freshly appended round record). The second — "the annual processes the
human's own city pass" — was also wrong: an instrumented
`close_staged_turn` shows the turn-49→50 annual changes **no** compared
field (no map, cities, wonders, diplomacy or unit diffs; the turn-48
annual's only change is the two barbarian births). The real drop is an
**unstaged opponent order at civ 2's turn-50 pass**: the first was civ
2's founding — `FoundCity { unit: 0 }` at (66, 36), CRT `0xb404d22d` —
now witnessed (`import-opponent-founding.json` `third_founding`:
deletion marker -300, two extra site offsets, ten fertility clears,
every viewer's cache byte at the site set to 2) and staged as the third
`FoundingCase`, with the knowledge surviving the founding.

Civ 2's next orders — unit 3's recorded turn-50 moves — are where the
checked range now ends, and the first measurement pass taught more than
it staged. The native measurements in
`import-opponent-trade-contact.json` (`turn50_exhaustion_reset`,
`turn50_zoc_refusal_snapshot_state`) establish:

- The end-of-turn-49 exhaustion of the civ 2 mover is real and
  measured: the twentieth southward refusal resets the private byte to
  zero and the spent byte takes the mover's full allowance (6 thirds
  for type 16), matching the witnessed slot-19 rule at 3 thirds.
- From the staged snapshot's round-close state (the engine's
  construction — its record still holds the end-of-49 exhaustion),
  the native refuses the recorded southward order outright (done flag
  only) and additionally claims the origin tile owner byte for civ 2
  (tile byte 8771: 86→38). An earlier draft of this slice reported
  that state as "the engine's pre-order snapshot verbatim" with "no
  tile change"; both claims were wrong and are corrected by the
  computed diffs in the artifact.
- The staged snapshot's stale exhaustion is not unique to this unit:
  the same gap exists for any opponent acting on consecutive turns
  (first seen at turn 44). The native's runtime movement state at each
  order is now witnessed (`import-turn-start-refresh.json`, owner
  decision 2026-11-26 to enter this territory): the annual zeroes
  every live unit's spent byte and order counter, and the per-civ
  turn start clears the done flags of the pass's own units, so civ 2's
  unit-3 order executes from flag 0 / spent 0 / counter 0 — not the
  snapshot's end-of-49 exhaustion record. The order measured from that
  refreshed state returns the refusal with the done-flag write
  `[[6, 0, 64], [16, 0, 1]]` — exactly the shape
  `scenario::opponent_stack`'s refusal paths already apply — plus the
  origin tile owner claim `[8771, 86, 38]`.
- **Staged (2026-11-27):** the naval-allocation route now applies the
  witnessed annual refresh at the turn-49 -> 50 close and the
  witnessed turn-start flag clears at civ 2's turn-50 pass start, and
  the re-admitted turn-50 zone case stages the southward refusal with
  its owner-byte claim (world owner nibble and the saved tile mirror;
  no knowledge row changes, matching the witness). The recorded
  westward hop (41,35) -> (42,36) stages first on the existing
  generic move path, so the refusal runs from the witnessed refreshed
  state with `moves_left` 3. Honest caveat (review #438): that hop's
  destination owner claim is an unwitnessed staged reconstruction —
  the native's turn-49 trade measurement claims record 1420 at hop
  time and leaves record 1461 at owner 5 for the turn-50 refusal to
  claim (`[8771, 86, 38]`) — so in the engine the refusal's owner
  write is currently a no-op and the observable outcome (the tile
  ends owned by civ 2) matches. The route test pins the owner byte
  either way. The route now replays civ 2's whole turn-50 pass
  with all 59 human tiles retained and reaches the human's turn 50
  with the saved view and checkpoint determinism intact — the #433
  boundary is gone. Scope-outs stand: the turn-start's unseen-tile
  attribute byte and the annual's byte-1 presence/improvement
  reconciliation (an argument from the staged orders' witnessed tile
  writes, not a measured equivalence) are presentation ground truth;
  the refresh kernels and the owner claim are scoped to the witnessed
  naval-allocation boundary, not generalized.

The measured refusal also **corrects the movement kernel's ZOC
reading** (recorded in `docs/evidence/README.md`): the native refuses
the same-enemy zone-of-control crossing outright while
`engine::movement` relocates the mover and zeroes its movement. The
staged route never admitted the relocation (`stage` rejects
`zoc_ended`); correcting the kernel touches core movement semantics,
campaign goldens and AI behavior, and stays flagged for an owner
decision. Nothing here claims faithful import (#197/#198) or changes
the experimental `playable_import` gate.

This is an engine diagnostic. The `m17-turn49-boundary` worktree at
`/home/diego/review-tmp/totengine-m17-turn49-boundary` contains
uncommitted diagnostic logging in `human/saved_view.rs` and
`human/staged_round.rs` (CONTACT2, CITY9 and SLOT41 dumps); leave those
diagnostics out of production commits. The local working trace is
`/tmp/totengine-m17-turn49-empty-city.log`; the scratch probes are
`/home/diego/review-tmp/opencode/probe_contact.py` and
`/home/diego/review-tmp/opencode/bisect_value.py`. If those are gone,
reproduce the route described above using the checked Original export.

### Turn-50 continuation

First measurement after the human's turn 50 (2026-11-27, engine diagnostic
only, nothing staged). On the end-turn-only `SavedNavalAllocationV1` route,
the human (civ 4) ends turn 50 with no unit orders and no pending decision.
The opponents then run:

- civ 5, order 1: `move 10 → (44, 38)` keeps the saved view (59 tiles);
- civ 5, order 2: `move 19 → (44, 42)` is the **first fallback**. The saved
  view drops and the engine view shows 60 tiles.

Slot 19 is civ 5's fortified type-2 unit at (44, 40). The order steps it
south into civ 5's own size-one city 9. On turn 49 native **refused** this
order: done marker `raw6` 0→64, one refusal byte, no movement spent (see
§Next continuation case). On turn 50 the engine resolves it as an ordinary
move, so `try_saved_opponent_move` rejects the projection and the saved
view ends.

**Measured (2026-11-27).** `tools/import_turn50_civ5_check.py`
(`docs/evidence/import-turn50-civ5.json`, byte-identical reruns) rebuilds the
published staged snapshot, applies the measured annual reset and civ 5's turn
start, and runs the recorded order in a fresh emulator for each case. The
turn-49 pre-order control reproduces the published refusal
(done flag 0→64, counter 0→1, nothing spent). From the
refreshed state native **accepts** the order: the unit moves to (44,42),
spends its 3 thirds, sets the done flag and direction, and raises the order
observation; the annual's spent/counter reset is the enabler, not the
turn-start flag clear (annual-only and manually cleared-flag cases match).
The engine's plain move matches the witnessed movement from this refreshed
state. The first order keeps the 59-tile saved view, and the second triggers
the fallback to 60 tiles. The route test checks both transitions. After the
human ends turn 50 it steps three times, logs
`T 50 C 5 move 10 44 38 = moved` then `T 50 C 5 move 19 44 42 = moved`, and
leaves slot 19 at (44,42) with no moves left — the same endpoint and 3-thirds
cost the native witness measured. Scope: the staged snapshot is the engine's
construction and civs 2-4's turn-50 passes are not witnessed. Nothing is
staged by this measurement.

Reproduction: drive the session as
`installed_turn49_exchange_approach_writes_the_witnessed_direction`
(`crates/engine/src/human/staged_round.rs`) does. That means EndTurn only,
choosing `available[0]` at the turn-48 research prompt, until
`view().observation.turn == 50` in `Phase::Human`. Then submit
`Command::EndTurn` and step with `advance(1)`. Print each new
`game.log()` line, and stop when `saved_move_state` goes from `Some` to
`None`. The log lines are `T 50 C 5 move 10 44 38 = moved` and
`T 50 C 5 move 19 44 42 = moved`.

The [linked-pair measurement](evidence/import-turn50-civ5-pair.json)
checks the local state the live engine replay actually reaches after the
first order. Slot 19 has slot 41 ahead of it in the origin stack. Substituting
the exported pair and local state into the prepared native context still
produces the southward move at a cost of three thirds. Both links clear,
the origin stays occupied by slot 41, and the destination gains the unit bit
in the map and civ 5's cache. The human's explored tiles and full remembered
improvement cache are unchanged. This pins the departure deltas independently
of the lone-mover probe. The broader native turn-start reconciliation is
outside this comparison.

The schema-20 experimental replay retains the human view through this
departure. It checks the exact pair and local context, charges three thirds,
and matches the saved-record, map and cache changes. Its checkpoint
restores the same view and records. Schema 19 retains the earlier fallback
described above. The checked replay remains experimental.

On this engine route, schema 20 keeps the saved view through the rest of
civ 5's pass and all of civ 6's. The first later fallback is civ 7's
`move 33 → (12,42)`. Slot 33 leaves a road at (13,43) with two thirds of
engine movement left and enters the field stack with slot 7. Its saved
spent byte is still zero after the previous step.

The [two-order witness](evidence/import-turn50-civ7-road.json) runs the
preceding road step and the occupied-tile attempt in sequence from the
exported local boundary. Native spends one third on the road step. It
then spends the remaining two thirds and draws once from the CRT while
leaving slot 33 at (13,43). That differs from the engine's plain move to
(12,42). The second call leaves stack links, tile fields and remembered
improvements intact. This measures two callbacks under a reconstructed input.

Schema 21 reproduces those deltas on the checked replay, including one CRT
draw and zero movement left at (13,43). The human's 59-tile view survives
both orders and a checkpoint round trip. Schema 20 retains its earlier
fallback. Both recipes are experimental.

The next fallback on schema 21 comes after slot 40 moves to (11,49) and
preserves the saved view. Slot 42 then moves from (15,43) to slot 33's road
tile at (13,43). The engine spends one third and falls back to 60 tiles.
The [native arrival witness](evidence/import-turn50-civ7-arrival.json)
spends three thirds for that move, links slot 42 ahead of slot 33, and
preserves the 59-tile human view and CRT state. The witness composes the
earlier slot-33 orders with the local arrival inputs. It omits slot 40's
intervening move and the remaining native turn sequence.

Schema 22 checks the measured road connection, stack, records and local
cache before staging the arrival. The experimental route matches the
three-thirds cost, stack links and observation deltas, and keeps the
59-tile human view through checkpoint restore.

After the arrival, schema 22 keeps the saved view through the remaining
civ-7 orders, round close and the first preparation steps of turn 51.
Civ 2's first order, slot 3 east to (44,36), triggers fallback. Before
that order the unit has six thirds in the engine and a stale spent byte
of six in the saved record. The [turn-51 witness](evidence/import-turn51-east.json)
shows that the native annual refresh clears the spent byte and the
bounded civ turn start clears the done flag. The native order stays
in place even after both refreshes, setting the done flag and
incrementing the order counter. It leaves the human's view and the
order's CRT intact. Schema 22 moves and drops the saved view.

Schema 23 stages the witnessed refresh for slot 3 and the first eastward
refusal. The 59-tile view, map and cache bytes, and CRT remain intact
through this order and checkpoint restore. Runtime support for further
attempts is scoped below. Refresh evidence for other units remains open.

The schema-23 route preserves the view through five other civ-2 orders
and falls back on slot 3's second eastward attempt. The
[retry witness](evidence/import-turn51-retries.json) matches the local
records and CRT before that attempt, then supplies repeats through
attempt 22. Native increments the counter through attempt 19. Attempt
20 resets it and records six spent thirds. The unit stays in place and
the map, memories and CRT stay intact. The probe supplies these orders
directly and establishes no wider AI scheduling behavior.

Schema 24 reproduces the retry counter through attempt 19 and exhaustion
in place on attempt 20. The experimental route then reaches the human's
turn 51 with the saved view still active and 59 explored tiles. Its
checkpoint restores the same view, unit records, tiles and memories.

The [turn-51 input witness](evidence/import-turn51-human.json) compares
supplied anchors in that prepared human state. Native reaches its
first input poll with the existing research project and all 59 tiles.
The engine and native selectors agree on all five anchors. The
schema-24 command rejects Wait for the measured actors outside the
city stack during candidate selection and rejects the stack member
during next-unit observation. The shared client cycles selection
when candidate selection rejects. A supplied
anchor of (61,5) shows the divergence: native waits slot 9 and selects
slot 6, while the client cycles to slot 18.

Schema 25 accepts the witnessed first Wait for all four selected actors.
It verifies the next unit's observation with the remote-barbarian check
and retains the map, memory and CRT. The shared client test supplies
(61,5), waits slot 9, selects slot 6 and restores that selection from a
checkpoint. Other human orders and the native turn-51 viewport are
outside the measured comparison.

The [Wait-cycle witness](evidence/import-turn51-wait-cycle.json) starts
from (61,5) and supplies thirteen successive native Wait commands.
Native cycles the five units, clearing earlier deferrals when the
current actor is the only ready unit left. The selected unit and captured
records recur after commands 5 and 13. The map, memory and CRT remain
intact. Schema 25 starts this route with the witnessed first Wait and
uses selection-only cycling on the next press. This comparison covers
the supplied anchor and sequence.

Schema 26 stages the checked recurring states. The engine regression
restores after the first reset, reaches the same state at Wait 13, and
continues into the next cycle. The shared client with the supplied anchor
records the sequence through the first reset and restores slot 26 as
the active unit.

The [Skip witness](evidence/import-turn51-skip.json) measures the prepared
turn-51 callback both directly and after the first Wait. The native
callback spends three thirds in place and leaves the map, caches and
CRT intact. The separate selector returns slot 6 from the exhausted
slot 9, or slot 26 from the exhausted slot 6 when slot 9 was deferred.
Schema 26 rejects both commands and keeps the checkpoint. This is the
next measured human-order gap on the route.

Schema 27 stages those two Skip commands with the witnessed three-third
cost and verifies the saved observation before committing. The engine
and shared client regressions restore the next focus while preserving
the map and remembered improvements.

The [northwest city departure](evidence/import-turn51-city-departure.json)
now verifies a relocating human order on turn 51. Slot 26 can be selected
directly at (53,9) or reached by Wait then Skip from (61,5). The native
callback and engine agree on the six-thirds movement to (52,8), the
broken stack links, the two destination tile writes and the one
human cache write. Both keep 59 explored tiles and the same CRT. The
separate native selector and the checkpointed engine select slot 18.

The [following northwest order](evidence/import-turn51-followon.json)
matches on both prepared paths. Slot 18 moves to (50,8) for six thirds
and reveals exactly one tile at (48,8). The native callback and engine
agree on all captured map and cache writes, retain the same research
and CRT, and select slot 36 next. The shared client checkpoint restores
the resulting 60-tile view and slot-36 focus.

The same witness records the next field-stack arrival. Slot 36 leaves
the city and links ahead of slot 26 at (52,8), spending six thirds
without expanding the view. After the Wait-and-Skip prefix, the native
selector clears slot 9's deferral and selects it. The engine currently
rejects the stack arrival atomically on both paths.

Schema 28 stages the checked arrival and verifies its observation before
committing. The engine matches the six-third charge, the two stack
links, the origin occupancy changes and the next slot. The shared client
keeps 60 explored tiles and restores slot 9 from the checkpoint.

After End Turn, both tested schema-28 paths retain 60 tiles through
civ 5's city-9 production choice and three moves. Slot 30's northeast
move leaves its saved spent byte at zero, and the northward move into
slot 41's field stack triggers fallback. The [60-tile native witness](evidence/import-turn51-civ5-exhaustion.json)
exports the actual Wait-and-Skip route at the boundary before both
orders. Native spends three thirds and writes direction 0 on the
first move. The second spends the remaining three thirds and draws
once from the CRT, leaving slot 30 in place. The human's 60-tile view
survives both callbacks.

Schema 29 stages that budget and exhaustion through the existing
partial-movement kernel. The engine checks the measured approach
state, restores at that boundary, and reproduces the one CRT draw
and exhaustion in place. Both tested prefixes retain the 60-tile
human view and restore the same captured state. Schema 28 retains
its original fallback.

Both schema-29 prefixes keep 60 tiles through civ 5's next two moves.
The first later fallback is slot 41 attacking slot 3 at (42,36).
The [combat witness](evidence/import-turn51-civ5-combat.json) uses the
actual local engine boundary with the full map and memories. Native
removes slot 3 while the damaged attacker remains at (42,38). The
human keeps 60 explored tiles. The engine wins the attack but falls
back to 61 tiles in schema 29.

Schema 30 stages the witnessed attack and checks the resulting
observation. Damage cuts the attacker's allowance from six thirds
to three, so the three spent thirds exhaust it. The stage carries
the measured reciprocal treaty writes and raw combat records.
Both tested prefixes keep 60 explored tiles and reproduce the
same view and CRT after checkpoint restore. Other changed native
civ fields remain outside the staged model.

Both prefixes retain 60 tiles through civ 5's remaining pass and all
of civ 6's. The [civ-7 founding probe](evidence/import-turn51-civ7-founding.json)
uses the actual schema-30 state before slot 4 founds city 12 at (16,46).
Native consumes the settler, records the new site and city across the
map and memory arrays, and keeps the human view at 60 tiles with the
city still hidden. The CRT remains intact. Schema 30 instead falls
back to 61 tiles on the founding.

Schema 31 stages the settler removal, city count, site and fertility
writes, and all seven memory updates. The city remains hidden and the
saved view stays at 60 tiles with the same CRT on both tested prefixes
and after checkpoint restore. The hidden city uses the engine's
normalized identity, label, flags, initial build and worked tiles.
The probe retains the other native civ changes for later analysis.

The [slot-33 probe](evidence/import-turn51-civ7-stack.json) starts three
engine orders after the founding. Native refuses the southwest step
from (13,43) into the friendly unit at (12,44), increments the attempt
byte and clears the mover's order to 255. It keeps both stacks, all
60 explored tiles, the movement expenditure and the CRT intact.
Schema 31 moves the unit and falls back to 61 tiles.

Schema 32 stages exactly the two measured record writes and mirrors
order 255 in the engine unit. Both tested prefixes retain the 60-tile
view and restore the same saved state at this refusal.

After slot 40's next move, the [slot-42 probe](evidence/import-turn51-civ7-slot42.json)
witnesses a second refusal at (12,44). The prepared native callback
increments only slot 42's attempt byte. Both stacks, movement spent,
the 60 explored tiles and the CRT are preserved. Schema 32 moves
slot 42 and falls back to 61 explored tiles.

Schema 33 stages that single attempt-byte write. Both tested prefixes
keep the full saved projection apart from that byte, retain 60 explored
tiles and restore the same checkpoint at the refusal.

The [retry probe](evidence/import-turn51-civ7-retries.json) starts from
the schema-33 state after both first refusals. The 193 supplied
slot-33 moves change only the attempt byte. It wraps every twentieth
refusal and ends at 14. Schema 34 stages the witnessed per-order
write. Both tested prefixes keep 60 explored tiles through the
engine's action cap, round close and civ 2's pass into human turn 52.
Native retry scheduling remains unmeasured.

The [turn-51 round-close probe](evidence/import-turn52-round-close.json)
measures the annual callback after the engine's action cap. It clears
11 spent bytes and two attempt bytes with no human knowledge change.
Schema 35 stages that refresh. Native and the engine annual mechanics
both advance the CRT once, at barbarian city selection on the native
path. The engine's turn-start event phase adds the second draw.
Native event scheduling and human turn-52 input remain outside this
probe.

The [civ-2 turn-start comparison](evidence/import-turn52-civ2-pass.json)
separates the retained observation snapshot from the current engine
economy. City 8's saved record has 16 shields and build item 15. The
live city has 22 shields and build item 0. The native run with the
saved record produces a type-15 unit in slot 0 from city 8. Substituting
that city's live food, shield and build values removes the birth.
Both native runs draw twice after the city callbacks in AI planning.
The engine processes city food and shields, keeps the saved observation
records and draws zero. None of these native AI mutations is staged.

The [turn-52 input probe](evidence/import-turn52-human.json) compares
all 2,000 selector anchors with the supplied field stack at (52,8).
Native selects slot 26 at (53,9). Its first Wait or Skip selects slot
36 and retains the 60 explored tiles and CRT. Schema 36 stages those
two first-input branches and restores their saved focus and state
from a checkpoint.

The [slot-36 probe](evidence/import-turn52-slot36.json) takes both
schema-36 prefixes and supplies Wait and Skip in separate callbacks.
All four cases select slot 18. Schema 37 stages the measured
deferral or spending and direction writes, preserving the 60-tile
view and CRT. The new focus and saved state restore from a checkpoint.

The [slot-18 probe](evidence/import-turn52-slot18.json) supplies
each actual schema-37 checkpoint state after the two field-stack
inputs. Its eight cases select slot 9. Schema 38 stages the measured
deferral or spending and direction writes and preserves the 60-tile
view, memories and CRT across checkpoint restore.

The [slot-9 probe](evidence/import-turn52-slot9.json) starts from
the eight actual schema-38 checkpoints after the first three inputs.
All 16 prepared callbacks select slot 6. Schema 39 stages the
matching Wait and Skip writes and keeps the 60-tile view, memories
and CRT across checkpoint restore.

Next, satisfy the admitted **saved-human-view/continuation** recipe and stock
resource/record/phase predicates, including any unresolved pending-choice
context. Declare and measure normalization without waiving unknown native
fog/pending-state requirements; do not silently reuse either experimental
recipe. Then implement #198's separate atomic entry and both-client acceptance.

The contract explicitly selects an **engine** opponent/configuration/seed
policy and does not claim original AI mission/cache/shared-RNG continuation.
Full native AI remains the separate #117 program with its existing client
gate. Broader movement, cargo, conversation, direct-reveal and city/AI-cache
lifecycle work must be assessed against the admitted profile and declared
normalization, rather than automatically made universal import prerequisites.
This does not waive any frozen predicate: unsupported required input behavior,
unknown fog/pending state or incomplete dependencies still reject, and no
privileged human driver or hidden-state leak is approved.

This is implementation progress, not milestone/release acceptance. The owner
launches milestone reviews and accepts the new route on both clients.

## Since #365 (2026-11-24 – 2026-11-29)

Merged after the boundaries above, all on `main`:

- **#369** batches the import preparation: `totctl inspect-original-save`
  reports dependency, snapshot, phase and saved-view checks from one capture;
  the scenario picker keeps its schedule; the native trailer trace covers the
  prefix before `EVNT`. The pinned save's post-city reads account for 1,853
  prefix bytes and 1,276 event-section bytes through EOF.
- **#382** verifies the pinned save's first orders and turn handoff from the
  prepared input witness.
- **#422–#427, #429, #433, #436, #437** extend the checked Original replay
  through the complete turn-49 close and the witnessed civ-2 turn-50 founding,
  while recording the movement-kernel divergence honestly.
- **#438** witnesses the movement refresh and stages civ 2's whole turn-50
  pass. See §Turn-50 continuation for the later civ 5 measurement (#444).

Its review-artifact facts are unchanged: no faithful profile is admitted,
`playable_import` stays false, and #198's atomic entry plus owner acceptance
remain open. Milestone 18 (#374) and milestone 19 (#378) slices merged in the
same range and keep their own acceptance gates.
