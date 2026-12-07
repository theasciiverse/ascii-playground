#!/bin/sh
# Records the catalog preview at 100x30 (hub/RECORDING.md): a tour of the
# gallery, from the slime dish (magnified for a moment with a held Enter)
# through Chroma Spiral, Numbers, Wobbly, Box fun, Stacked sin waves, oeö,
# Balls and Dyna, keys sent through tmux on a socket of its own. Ended by
# SIGTERM, then capped at 15 fps. Needs tmux, asciinema 3 and uv (for pyte).
#
#   asciiverse/record-preview.sh target/release/ascii-playground asciiverse/ascii-playground.cast [seconds]
set -eu
binary=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
out=$(pwd)/$2
seconds=${3:-36}
here=$(cd "$(dirname "$0")" && pwd)
home=$(mktemp -d)
sock=apg-preview-$$
trap 'tmux -L "$sock" kill-server 2>/dev/null; rm -rf "$home"' EXIT
mkdir "$home/bin" && cp "$binary" "$home/bin/ascii-playground"
cd "$home"  # nothing in the recording names a local path
tmux -L "$sock" new-session -d -s preview -x 100 -y 30 -c "$home" \
  "HOME='$home' PATH='$home/bin:$PATH' TERM=xterm-256color COLORTERM=truecolor LANG=C.UTF-8 \
   asciinema rec --overwrite -q --window-size 100x30 --idle-time-limit 2 \
   --capture-env TERM,COLORTERM,LANG --title 'ASCII Playground' \
   --command 'timeout --foreground -s TERM $seconds ascii-playground' '$home/raw.cast'"
key() { sleep "$1"; tmux -L "$sock" send-keys -t preview "$2"; }
sleep 3.5
i=0; while [ $i -lt 12 ]; do key 0.15 Enter; i=$((i + 1)); done  # lean in over the dish
key 1.5 Right  # Chroma Spiral
key 3.5 Right  # Numbers
key 3.5 Right  # Wobbly
key 3.5 Right  # Box fun
key 3 Right    # Stacked sin waves
key 3 Right    # oeö
key 3 Right    # Balls
key 3 Right    # Sin Sin
key 2.5 Right  # Dyna, drawn by the wandering cursor
while tmux -L "$sock" has-session -t preview 2>/dev/null; do sleep 0.5; done  # asciinema ends with the timeout
sleep 1
uv run -q --with pyte python -I "$here/cast-cap-fps.py" "$home/raw.cast" "$out" 15
