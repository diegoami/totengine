# Track fragments

Each sub-session writes `docs/tracks/fragments/<track>.md` with one heading per shared file it must not edit
(`AGENTS.md`, `docs/remote-handoff.md`, `docs/evidence/README.md`, `docs/evidence/mutations/README.md`, `CHANGELOG.md`, `Makefile`, `ai_ferry.rs` mod lines, baseline), text ready to paste.
The orchestrator applies them in one commit per track and then deletes the fragment.
