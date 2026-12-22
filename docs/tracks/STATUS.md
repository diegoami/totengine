# Track status

Kept by the orchestrator. One row per track.

| Track | Session | Branch | Status | Merged SHA | Open issues |
|---|---|---|---|---|---|
| 0 smoke | session_01DzM9LNvYqUPSgbdSa47Vxw | - | done: OK (fixtures restore in a child), archived | - | - |
| A | session_01DzM9LQPyPFNRyJa2TkSsPM | `claude/track-a-release-and-followups` | running (A1 applies: v0.27.0 is tagged at `1ede7aa`) | - | #743, #744 |
| B0 | session_01DzM9LNKiqmK8iPJqKcdNDm | `claude/track-b0-slot0-harness` | running | - | #741 (scope) |
| B1-B6 | - | - | blocked on B0 | - | - |
| C | session_01DzM9LLuqcycg6UEVWtifvE | `claude/track-c-human-unit-loop` | running | - | - |
| D | - | - | blocked on B, C | - | - |
| E | - | - | waiting for the owner | - | - |
| F | - | - | queued: starts when A, B0 or C finishes (three-child limit) | - | - |
