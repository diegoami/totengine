#!/usr/bin/env bash
# Cloud-session bootstrap for ToTEngine: restore the private fixtures (verified
# archives, described by docs/private-artifacts.json), prepare the probe Python
# environment, bring the OpenCiv2 references to their pinned revisions, write a
# sourceable env file and run the smoke checks. Idempotent: a complete tree, a
# verified part and a venv are reused. Never prints the rclone configuration or
# secrets and never writes fixtures inside a checkout.
#
#   bash tools/cloud_setup.sh              # Test of Time only (what it always did)
#   bash tools/cloud_setup.sh mge          # Multiplayer Gold Edition only
#   bash tools/cloud_setup.sh references   # the two OpenCiv2 checkouts at their pins
#   bash tools/cloud_setup.sh tools        # OpenCiv2 binaries, their toolchain and the .NET SDK
#   bash tools/cloud_setup.sh disc         # the MGE disc image (about 600 MB; not in "all")
#   bash tools/cloud_setup.sh all          # tot, mge, references and tools
#   bash tools/cloud_setup.sh tot mge      # any list
#
# The editions stay apart: MGE needs nothing from ToT, the ToT golden check needs
# nothing from MGE, and an explicit request for a missing edition fails by name.
set -euo pipefail

cd "$(dirname "$0")/.."

components=("$@")
[[ ${#components[@]} -eq 0 ]] && components=(tot)
chosen=()
for c in "${components[@]}"; do
    case "$c" in
        all) chosen+=(tot mge references tools) ;;
        tot|mge|references|tools|disc) chosen+=("$c") ;;
        *) echo "cloud setup: unknown component '$c' (tot, mge, references, tools, disc or all)" >&2; exit 2 ;;
    esac
done
has() { local c; for c in "${chosen[@]}"; do [[ "$c" == "$1" ]] && return 0; done; return 1; }

root="${TOTENGINE_DATA_DIR:-$HOME/totengine-data}"
# A CIVTOT_HOME that already holds the install and its disassembly keeps its place.
if [[ -n "${CIVTOT_HOME:-}" && -s "$CIVTOT_HOME/civ2.bak" && -s "$(dirname "$CIVTOT_HOME")/t14/bak.asm" ]]; then
    root="$(dirname "$CIVTOT_HOME")"
fi
venv="${TOTENGINE_PROBES_VENV:-$HOME/totengine-probes}"
envfile="${TOTENGINE_CLOUD_ENV_FILE:-$HOME/.config/totengine-cloud.env}"
# An earlier run's variables (an edition or a reference not asked for now) are kept.
if [[ -f "$envfile" ]]; then set +e; source "$envfile" 2>/dev/null; set -e; fi

if has tot || has mge || has tools || has disc; then
    if ! command -v rclone >/dev/null 2>&1; then
        if [[ -x "$HOME/.local/bin/rclone" ]]; then
            export PATH="$HOME/.local/bin:$PATH"
        else
            echo "cloud setup: installing rclone into $HOME/.local/bin" >&2
            arch="$(uname -m)"
            case "$arch" in
                x86_64|amd64) rclone_arch=amd64 ;;
                aarch64|arm64) rclone_arch=arm64 ;;
                *) echo "cloud setup: unsupported architecture $arch for automatic rclone install" >&2; exit 1 ;;
            esac
            tmp="$(mktemp -d)"
            mkdir -p "$HOME/.local/bin"
            if ! curl -fsSL "https://downloads.rclone.org/rclone-current-linux-${rclone_arch}.zip" -o "$tmp/rclone.zip"; then
                rm -rf "$tmp"
                echo "cloud setup: rclone download failed; install rclone and rerun" >&2
                exit 1
            fi
            python3 - "$tmp/rclone.zip" "$tmp/out" "$HOME/.local/bin/rclone" <<'PY'
import pathlib, sys, zipfile
zipfile.ZipFile(sys.argv[1]).extractall(sys.argv[2])
out = pathlib.Path(sys.argv[2])
src = next(out.glob("rclone-*/rclone"))
dst = pathlib.Path(sys.argv[3])
dst.write_bytes(src.read_bytes())
dst.chmod(0o755)
PY
            rm -rf "$tmp"
            export PATH="$HOME/.local/bin:$PATH"
        fi
    fi
    editions=()
    has tot && editions+=(tot)
    has mge && editions+=(mge)
    has tools && editions+=(tools)
    has disc && editions+=(disc)
    echo "cloud setup: restoring ${editions[*]} into $root"
    python3 tools/restore_fixtures.py restore --editions "$(IFS=,; echo "${editions[*]}")" --data-root "$root"
fi

# What the identification says about each restored edition (and nothing more: files
# being present does not show that the original game runs in this environment).
summarize() {  # EDITION ROOT [STRICT]
    python3 - "$1" "$2" "${3:-0}" <<'PY'
import json, os, subprocess, sys
edition, root, strict = sys.argv[1], sys.argv[2], sys.argv[3] == '1'
run = subprocess.run([sys.executable, 'tools/install_inventory.py', '--edition', edition, '--root', root,
                      '--json'], capture_output=True, text=True)
try:
    info = json.loads(run.stdout)['editions'][edition][0]
except (ValueError, KeyError, IndexError):
    print('  %s: the inventory could not read %s' % (edition, root))
    sys.exit(1)
if info.get('status') != 'ok':
    print('  %s: %s %s' % (edition, info.get('status'), '; '.join(info.get('notes', []) + info.get('warnings', []))))
    sys.exit(1)
for item in sorted(info['executables'].values(), key=lambda i: i['file']):
    named = item.get('label') or 'UNRECOGNIZED (%s)' % '; '.join(item['evidence'][:2])
    print('  %s %s: %s' % (edition, item['file'], named))
    if strict and item['identity'] != 'recognized' and os.environ.get('CIVMGE_INVENTORY_STRICT', '1') != '0':
        sys.exit(1)
patch = info.get('runtime_patch')
if patch:
    print('  %s: the runtime executable keeps %s\'s code byte for byte: %s'
          % (edition, patch['original'], 'yes' if patch['code_identical'] else 'NO'))
target = info.get('cleanroom_target')
if target:
    print('  %s against the OpenCiv2 Cleanroom target: version %s, patch level %s, executable hash %s'
          % (edition, *('matches' if target[k] else 'DIFFERS' for k in (
              'version_string_matches', 'patch_level_matches', 'executable_sha256_matches'))))
PY
}

failed=0
tot_home=""
if has tot || [[ -s "$root/CIVTOT/civ2.bak" ]]; then
    if [[ -s "$root/CIVTOT/civ2.bak" ]]; then
        tot_home="$root/CIVTOT"
        export CIVTOT_HOME="$tot_home"
        summarize tot "$tot_home" || failed=1
    fi
fi
mge_home=""
if has mge || [[ -s "$root/CIVMGE/civ2.exe" ]]; then
    if [[ -s "$root/CIVMGE/civ2.exe" ]]; then
        mge_home="$root/CIVMGE"
        export CIVMGE_HOME="$mge_home"
        summarize mge "$mge_home" 1 || failed=1
        [[ -s "$root/CIVMGE-disc/civ2.exe" ]] && summarize mge "$root/CIVMGE-disc" 1 || failed=1
    fi
fi
for c in "${chosen[@]}"; do
    case "$c" in
        tot) [[ -n "$tot_home" ]] || { echo "cloud setup: ToT was not restored" >&2; failed=1; } ;;
        mge) [[ -n "$mge_home" ]] || { echo "cloud setup: MGE was not restored" >&2; failed=1; } ;;
        tools) [[ -x "$root/dotnet/dotnet" && -s "$root/openciv2-build/OpenCiv2" ]] \
            || { echo "cloud setup: the OpenCiv2 binaries or the .NET SDK were not restored" >&2; failed=1; } ;;
        disc) [[ -n "$(ls -A "$root/disc" 2>/dev/null)" ]] \
            || { echo "cloud setup: the disc image was not restored" >&2; failed=1; } ;;
    esac
done

if [[ ! -x "$venv/bin/python" ]]; then
    python3 -m venv "$venv"
fi
if ! "$venv/bin/python" -c 'import unicorn, capstone' >/dev/null 2>&1; then
    "$venv/bin/python" -m pip install --quiet --disable-pip-version-check unicorn capstone
fi

fork="${OPENCIV2_REFERENCE:-}"
cleanroom="${OPENCIV2_CLEANROOM_REFERENCE:-}"
if has references; then
    echo "cloud setup: bringing the OpenCiv2 references to their pins"
    set +e
    ensured="$(python3 tools/openciv2_reference.py --ensure)"
    [[ $? -eq 0 ]] || { echo "cloud setup: a reference is not at its pin (see above)" >&2; failed=1; }
    set -e
    while IFS=$'\t' read -r name status path; do
        [[ "$name" == "fork" && "$status" == "at the pinned revision" ]] && fork="$path"
        [[ "$name" == "cleanroom" && "$status" == "at the pinned revision" ]] && cleanroom="$path"
    done <<< "$ensured"
fi

# The OpenCiv2 binaries and the .NET SDK: placed where their build expects them when
# the reference is a managed copy; a checkout of the owner's own is never written to.
dotnet_root="${DOTNET_ROOT:-}"
if [[ -x "$root/dotnet/dotnet" ]]; then
    dotnet_root="$root/dotnet"
    export DOTNET_ROOT="$dotnet_root" DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1
    echo "cloud setup: .NET SDK $(timeout 120 "$dotnet_root/dotnet" --version 2>/dev/null | tail -1)"
fi
if [[ -s "$root/openciv2-build/OpenCiv2" ]]; then
    if [[ -n "$fork" && -d "$fork" && "$fork" == "$root"/references/* ]]; then
        mkdir -p "$fork/build" "$fork/tools/toolchain"
        cp -p "$root/openciv2-build/OpenCiv2" "$root/openciv2-build/civ2-unittest" "$fork/build/"
        if [[ -d "$root/openciv2-toolchain" && -z "$(ls -A "$fork/tools/toolchain")" ]]; then
            cp -a "$root/openciv2-toolchain/." "$fork/tools/toolchain/"
        fi
        echo "cloud setup: OpenCiv2 binaries placed in $fork/build (built on x86-64 Linux; glibc 2.38 or later)"
    else
        echo "cloud setup: OpenCiv2 binaries are in $root/openciv2-build; that reference is not managed here,"
        echo "             so copy OpenCiv2 and civ2-unittest into its build/ yourself"
    fi
fi

mkdir -p "$(dirname "$envfile")"
umask 077
{
    [[ -n "$tot_home" ]] && printf 'export CIVTOT_HOME=%q\n' "$tot_home"
    [[ -n "$mge_home" ]] && printf 'export CIVMGE_HOME=%q\n' "$mge_home"
    [[ -n "$fork" ]] && printf 'export OPENCIV2_REFERENCE=%q\n' "$fork"
    [[ -n "$cleanroom" ]] && printf 'export OPENCIV2_CLEANROOM_REFERENCE=%q\n' "$cleanroom"
    [[ -n "$dotnet_root" ]] && printf 'export DOTNET_ROOT=%q\n' "$dotnet_root"
    printf 'export TOTENGINE_PROBES_VENV=%q\n' "$venv"
    if [[ -n "$dotnet_root" ]]; then
        printf 'export PATH="$DOTNET_ROOT":%q:"$PATH"\n' "$HOME/.local/bin"
    else
        printf 'export PATH=%q:"$PATH"\n' "$HOME/.local/bin"
    fi
} > "$envfile"

if has tot && [[ -n "$tot_home" ]] && [[ "${TOTENGINE_CLOUD_SKIP_GOLDEN:-0}" != 1 ]]; then
    bash tools/golden.sh check >/dev/null && echo "cloud setup: ToT golden check passed" || failed=1
fi

if [[ "$failed" == 1 ]]; then echo "cloud setup finished WITH PROBLEMS (see above)"; else echo "cloud setup ready"; fi
echo "  CIVTOT_HOME=${tot_home:-<not restored: bash tools/cloud_setup.sh tot>}"
echo "  CIVMGE_HOME=${mge_home:-<not restored: bash tools/cloud_setup.sh mge>}"
echo "  OPENCIV2_REFERENCE=${fork:-<not at its pin: bash tools/cloud_setup.sh references>}"
echo "  OPENCIV2_CLEANROOM_REFERENCE=${cleanroom:-<not at its pin: bash tools/cloud_setup.sh references>}"
echo "  DOTNET_ROOT=${dotnet_root:-<not restored: bash tools/cloud_setup.sh tools>}"
echo "  patches=${root}/patches ; disc image=${root}/disc (with: bash tools/cloud_setup.sh disc)"
echo "  probe python=$venv/bin/python"
echo "  env file=$envfile"
echo "  source '$envfile' in each shell before native probes or golden checks"
exit "$failed"
