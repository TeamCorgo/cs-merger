#!/bin/sh
# Builds the mods and the patched game into one folder, and resets settings.toml there.
#
# Change the paths here, or for one time only:
#   INPUT=/mnt/c/Games/CStorm/CSTORM.EXE OUTPUT=/mnt/c/Games/Modded bash build.sh
set -eu
cd "$(dirname "$0")"

INPUT="${INPUT:-CSTORM.EXE}" # the original exe, which is never changed
OUTPUT="${OUTPUT:-output}"   # the folder for the result

# Paths used by Corgo (WSL)
INPUT="/mnt/c/Users/User/Documents/originals/CSTORM.EXE"
OUTPUT="/mnt/c/GOG Games/Missionforce Cyberstorm/"

if [ ! -f "$INPUT" ]; then
    echo "error: there is no file $INPUT" >&2
    exit 1
fi
mkdir -p "$OUTPUT"
INPUT="$(realpath "$INPUT")"
OUTPUT="$(realpath "$OUTPUT")"

# The mods, the injector and settings.toml.
docker build --file injector/Dockerfile --output "$OUTPUT" .

# The patched CSTORM.EXE. The original is read-only (ro).
docker build --tag cstorm-patcher patcher
docker run --rm --network none \
    --volume "$INPUT:/input/CSTORM.EXE:ro" \
    --volume "$OUTPUT:/output" \
    cstorm-patcher

echo "Done: $OUTPUT"
