# Decision 0008 — ToT scenario platform, AI choice and reusable workflows

Status: accepted product direction, owner request 2026-11-08. Records the seven
targets in [mission.md](../mission.md); delivery is in [plan.md](../plan.md).
No release version, calendar schedule, AI port or license change is assigned.

## Context

The initial T0–T4 plan predates released playable clients and still defers author
tools and QoL behind a distant final phase. It also mixes historical estimates,
completed work and future promises. The owner now explicitly requires native
and browser ToT play using original assets, headless all-AI scenario testing,
scenario observation, a complete faithful UI with optional enhancements,
pluggable/different AIs, scenario opening/test/creation assistance, and recording
of playing and observation sessions.

Freeciv and C-evo sources make AI, client and workflow reuse worth evaluating.
The owner identifies ToT scenario compatibility as the niche; neither source
availability nor similar rules prove that another engine can run our scenarios.

## Decision

1. Organize delivery by product workstreams, shared mechanics and admitted
   scenario profiles, rather than a strictly sequential T0–T4 ladder. Keep
   standard games, both playable clients and scenario compatibility explicit.
2. Make scenario experiments, observation, recording and author assistance
   first-class programs. Build useful bounded slices with existing policies;
   they do not depend on external AI transport or a complete native-AI port.
3. Retain ToT's full interface/controls as the compatibility baseline and the
   existing accepted prototype/contracts as the planning basis. *(Amended
   2026-11-27 by [decision 0009](0009-client-design-direction.md): the
   prototype was provisional; the original game is the look-and-layout target,
   and the contracts bind engine/session boundaries, not visual layout.)* Review proposed
   additions against reference behavior. City production queues, rally points
   and alternative UI settings are explicit optional scope, not deferred
   automatically until all other work is complete.
4. Evaluate eligible C-evo/Freeciv planners, whole clients and workflows as real
   alternatives. Preserve the authoritative ToT simulation, scenario resources/
   events, filtered views, validated orders and versioned replay/private state.
   Benchmark strength separately from fidelity. Do not copy GPL game code or
   assume C-evo media is cleared; existing provenance/licensing rules remain.
5. Keep #117's exact original-AI reproduction as its own fidelity program, with
   unchanged proof obligations. It is not the sole route to capable opponents
   or a prerequisite for all other AIs. #118 is first within that program only.
6. Preserve the earlier client-first implementation gate: complete playable
   clients precede full-AI ports and external plugins. Read-only source studies,
   interface/benchmark design and existing-policy scenario tooling can proceed.
   This decision does not approve a privileged compatibility driver under 0003.
7. The main ToT experience requires original resources. Preserve the approved
   Isotrident fallback as optional artwork; Open demo is a limited demonstration.
   Full independent rules and public hosting remain separately scoped.
8. Record reproducible gameplay and observation sessions with explicit resource,
   engine, policy and scenario identities. Separate camera/perspective/notes
   from canonical orders/events. Stage audiovisual capture as a later recording
   package; current logs do not establish a complete video recorder.

## Superseded and retained commitments

This replaces the old plan's calendar ranges, sequential phase schedule and
blanket ban on new QoL before T4. It updates decision 0002's roadmap ordering and
broadens the AI planning context of 0007, without rewriting their historical
release acceptance. Decision 0005's both-client delivery, original UI study,
reviewed design and meaningful human acceptance remain in force. Decision 0003's
normal observation/order authority remains in force. The complete client and
AI gates require admitted coverage and explicit limits, not a renamed prototype.

GitHub programs #183–#190 extend the existing queue. Existing macro/mechanics,
client, ToTPP and AI issues are reused and cross-linked; planning does not close
unfinished implementation. Actual release candidates still use small coherent
themes and independent owner-launched review at the exact candidate SHA.

## Milestone alignment — owner follow-up, 2026-11-08

The owner then requested using this backlog to update milestones. Named future
packages 14–29 now carry bounded implementation/preparation stories, with no
numeric release versions or due dates. [The package map](../milestones.md)
records dependencies, the complete-client AI gates and remaining unscheduled
original-feature work. Historical milestones remain unchanged. Program epics
remain open across their child milestones; this is not a fixed final release
count, frozen review candidate or implementation launch.

## MCP agent interface — owner request, 2026-11-11

The owner added a Model Context Protocol server to the roadmap, both in headless
mode and with a client ([#250](https://github.com/diegoami/totengine/issues/250)).
MCP is a transport/adapter over the existing engine boundaries, not a privileged
driver: player-role tools see filtered observations only, every mutation is a
validated order or decision, and agent/protocol identity is recorded with orders,
checkpoints and session recordings. It is staged across the existing gates:

1. Headless read-only and existing-policy tools (inspection, diagnostics, runs,
   observer/recording queries) may be scoped as a tooling slice now.
2. Client-attached access to a running browser or desktop session is opt-in and
   local, exposes only the human's filtered view, and starts advisory-only; it
   needs a both-client attach contract.
3. MCP agents that act for a faction are external policies. They reuse #92's
   protocol obligations and remain behind the complete-client gate (item 6).

Original assets are never returned through MCP; transports stay local (stdio,
loopback). No milestone, version or implementation is assigned by this entry.

## MCP follow-up decisions — owner, 2026-11-12

Answering the questions in [mcp-client-attach.md](../mcp-client-attach.md) and
[#256](https://github.com/diegoami/totengine/issues/256):

1. **Item 6 is relaxed for one narrow case.** An MCP agent may play one or more
   civilizations in **headless, generated-campaign** runs now, labelled
   experimental (#256). It uses the existing validated order boundary, records
   its identity and replays without the agent. Agents in client games, in
   scenarios, and delegated actions in a human game (#257) remain behind the
   complete-client gate with #92. No strength claim is implied; #187 measures
   strength separately.
2. **Client-attached advisor (#255): MCP is served inside each client** over
   loopback Streamable HTTP. A shared MCP core and shared advisor code keep one
   implementation for both clients.
3. **Allow advisor** is an in-game menu switch, off by default.
4. **Civilopedia text** may be shared with the advisor only through a separate,
   explicit opt-in switch. This is a player-chosen exception to the
   no-original-assets rule, limited to text. Images and sounds are never sent.
5. Several advisors at once was not decided; the default is one connection.

## Experimental scenario entry — owner, 2026-11-18

The owner asked for scenario loading in the clients as a very important
feature ("In the client I cannot load a scenario though, that must be possible")
and chose the experimental route over waiting for full admission:

1. **The no-partial-play rule of [scenario-entry-contract.md](../scenario-entry-contract.md)
   is relaxed for one labelled path.** Both clients offer **Open scenario
   (experimental)**, separate from engine-checkpoint load and from generated
   games. It loads a scenario or classic save from the chosen installation with
   its own Rules, Events and art folder, and starts a fresh engine turn from it.
2. **Every gap is shown before the game starts.** A preflight lists what the
   engine cannot run for that file (unsupported event triggers and actions,
   Lua scripts, mid-game state that a fresh turn resets, opponent policy
   fallbacks). The player starts only after seeing it. Nothing is presented as
   faithful scenario play.
3. **Files the engine cannot decode are still rejected** with an actionable
   message (for example a truncated file, or a ToTPP 0x33 variant other than
   the decoded one; its multi-map framing decodes since v0.21.0, #331).
   Experimental entry never coerces data.
4. **classic-surface-032-v1 stays the faithful target.** #197/#198 keep their
   admission predicates; experimental entry is not native-import acceptance and
   closes neither. The gaps are then closed release by release, events first.
5. Sound effects (#322) are paused behind this work.
