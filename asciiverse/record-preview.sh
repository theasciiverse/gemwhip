#!/bin/sh
# Records a game's catalog preview, asciiverse/<id>.cast, to hub's
# RECORDING.md: 100x30, the 80x25 PC screen centred in it. Answers the
# opening questions (colour, fast PC), skips the title screens, then walks,
# whips and teleports through the first level with keys from a list.
# asciinema runs in a detached tmux pane, so nothing from this terminal
# gets in; a throwaway HOME and state folder keep real saves untouched.
#
#   cargo build --release && asciiverse/record-preview.sh lost-kroz
set -eu
id=${1:?usage: record-preview.sh <id>}
cd "$(dirname "$0")/.."
out=asciiverse/$id.cast
tmp=$(mktemp -d)
s=kroz-rec-$id
trap 'tmux kill-session -t $s 2>/dev/null || true; pkill -f "asciinema rec .*--title $id" 2>/dev/null || true; rm -rf "$tmp"' EXIT
rm -f "$out"
# KROZ_SAVE: a save file to start from (name=contents), restored with R
if [ -n "${KROZ_SAVE:-}" ]; then
  printf '%s' "${KROZ_SAVE#*=}" > "$tmp/${KROZ_SAVE%%=*}"
fi
tmux new-session -d -s $s -x 100 -y 30 \
  "env -i PATH=$PWD/target/release:/usr/bin:/bin:/snap/bin HOME=$tmp USER=player LOGNAME=player \
     KROZ_STATE_DIR=$tmp TERM=xterm-256color COLORTERM=truecolor LANG=C.UTF-8 \
   asciinema rec --window-size 100x30 --idle-time-limit 2 \
     --capture-env TERM,COLORTERM,LANG --title $id \
     --command '$id --mute' $out"
key() { tmux send-keys -t $s "$@"; }
sleep 1.5; key c; sleep 0.6; key f; sleep 3
# title, difficulty (novice), the screens before the game
key Space; sleep 1.2; key n; sleep 1.5; key Space; sleep 1.5; key Space; sleep 1.5
# Return to Kroz has one more page before its menu
[ "$id" = return-kroz ] && { key Space; sleep 1.5; }
key b; sleep 5; key Space; sleep 1
if [ -n "${KROZ_SAVE:-}" ]; then
  key r; sleep 0.5; key y; sleep 0.5; key a; sleep 4; key Space; sleep 0.5
fi
walk=${KROZ_WALK:-"Right Right Right Right Down Down Right Right w Right Right Up Up Right w Down Down Down Left Left w Right Right Right PageDown PageDown w Right Right Up t Left Left Up w Down Right Right Down w Left Up Up Right Right w Down Down Left Left t Right Up w Right Right Right Down w Left Left Up Up w"}
for k in $walk; do key $k; sleep 0.45; done
sleep 2
key Escape; sleep 1; key y; sleep 2; key Space; sleep 2
tmux kill-session -t $s 2>/dev/null || true
sleep 1
ls -la "$out"
