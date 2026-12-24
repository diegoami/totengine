# Claude Code orientation

Read and follow `AGENTS.md` for project orientation, workflow and hard rules.

## Cloud sessions

If the user says this is a cloud environment / cloud session, or
`TOTENGINE_RCLONE_CONFIG` is set while `CIVTOT_HOME` is missing or lacks
`civ2.bak`, run `bash tools/cloud_setup.sh` before any other work. It restores
the private fixtures, prepares `$HOME/totengine-probes/bin/python` with
`unicorn` and `capstone`, writes `$HOME/.config/totengine-cloud.env`, and runs
the golden smoke check. Then use `CIVTOT_HOME="$HOME/totengine-data/CIVTOT"`
and the probe venv (source the env file in each shell). Never print the rclone
secret or commit restored assets.

Two editions (owner, 2026-12-24): `bash tools/cloud_setup.sh all` also restores
Multiplayer Gold Edition (`CIVMGE_HOME`) and brings both OpenCiv2 references to
their pins (`OPENCIV2_REFERENCE`, `OPENCIV2_CLEANROOM_REFERENCE`) and the
OpenCiv2 binaries with the .NET SDK (`DOTNET_ROOT`); `mge`, `references`,
`tools` or `disc` asks for one of them. ToT remains the default and needs nothing from
MGE. An explicit request for an edition never uses the other one. Read
`docs/editions.md`, `docs/openciv2-reuse.md` and `docs/comparison-method.md`.
