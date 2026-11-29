#!/bin/sh
# Build the Twitch chat dock and install it as an OBS user plugin.
# Re-run after editing chat-dock.cpp or chat-relay.py; restart OBS to pick it up.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
build="$here/build"
dest="$HOME/.config/obs-studio/plugins/obs-twitch-chat-dock"

cmake -S "$here" -B "$build" -DCMAKE_BUILD_TYPE=RelWithDebInfo >/dev/null
cmake --build "$build" -j"$(nproc)"

mkdir -p "$dest/bin/64bit" "$dest/data"
install -m 755 "$build/obs-twitch-chat-dock.so" "$dest/bin/64bit/"
install -m 644 "$here/chat-relay.py" "$dest/data/"
echo "installed: $dest"
