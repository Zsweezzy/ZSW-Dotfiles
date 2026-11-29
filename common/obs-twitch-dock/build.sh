#!/bin/sh
# Build the Twitch docks and install them as an OBS user plugin.
# Re-run after editing the sources; restart OBS to pick it up.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
build="$here/build"
dest="$HOME/.config/obs-studio/plugins/obs-twitch-dock"

cmake -S "$here" -B "$build" -DCMAKE_BUILD_TYPE=RelWithDebInfo >/dev/null
cmake --build "$build" -j"$(nproc)"

mkdir -p "$dest/bin/64bit" "$dest/data"
install -m 755 "$build/obs-twitch-dock.so" "$dest/bin/64bit/"
install -m 644 "$here/chat-relay.py" "$here/twitch-info.py" "$dest/data/"

# The plugin was called obs-twitch-chat-dock before the stream-info dock.
rm -rf "$HOME/.config/obs-studio/plugins/obs-twitch-chat-dock"

echo "installed: $dest"
