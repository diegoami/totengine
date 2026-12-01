#!/usr/bin/env bash
# Restore Puma's install and saved disassembly to a new private directory.
# Cloud setup: supply TOTENGINE_RCLONE_CONFIG as a secret containing an rclone
# config with a [totengine-r2] remote scoped to read the totengine bucket.
# Supply a directory of privately transferred parts to restore offline.
# An already authenticated Wrangler CLI can also perform the restore.
set -euo pipefail
umask 077

target=${1:?Usage: restore-private-fixtures.sh NEW_DIRECTORY [PARTS_DIRECTORY]}
parts_directory=${2:-}
parent=$(dirname -- "$target")
mkdir -p -- "$parent"
stage=$(mktemp -d -- "$parent/.totengine-restore.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT

if [[ -e "$target" || -L "$target" ]]; then
    echo "Restore destination already exists: $target" >&2
    exit 1
fi

if [[ -z "$parts_directory" && -n ${TOTENGINE_RCLONE_CONFIG:-} ]]; then
    printf '%s\n' "$TOTENGINE_RCLONE_CONFIG" > "$stage/rclone.conf"
    unset TOTENGINE_RCLONE_CONFIG
fi

prefix=totengine-cloud/fixtures/puma/435aa32bb936a00a
for part in puma.tar.gz.part00 puma.tar.gz.part01; do
    if [[ -n "$parts_directory" ]]; then
        cp -- "$parts_directory/$part" "$stage/$part"
    elif [[ -f "$stage/rclone.conf" ]]; then
        rclone --config "$stage/rclone.conf" copyto "totengine-r2:$prefix/$part" "$stage/$part"
    else
        npx --yes wrangler@4.170.0 r2 object get "$prefix/$part" --remote --file "$stage/$part"
    fi
done

cat "$stage/puma.tar.gz.part00" "$stage/puma.tar.gz.part01" > "$stage/puma.tar.gz"
(
    cd -- "$stage"
    echo '435aa32bb936a00ade2236c8f865b5d4571f9ab0f5edd08ee0098fb748ef28a7  puma.tar.gz' | sha256sum --check
)
mkdir "$stage/restored"
tar --extract --gzip --no-same-owner --no-same-permissions --file "$stage/puma.tar.gz" --directory "$stage/restored"
test -s "$stage/restored/CIVTOT/civ2.bak"
test -s "$stage/restored/t14/bak.asm"
mv -T --no-clobber -- "$stage/restored" "$target"
test ! -d "$stage/restored"
printf 'CIVTOT_HOME=%s/CIVTOT\nDisassembly: %s/t14/bak.asm\n' "$target" "$target"
