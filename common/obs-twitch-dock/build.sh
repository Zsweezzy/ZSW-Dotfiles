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

# The two helpers are Rust binaries shipped in the plugin's data dir, where
# obs_module_file() finds them.
CARGO_TARGET_DIR="$build/rust" cargo build --release --quiet \
	--manifest-path "$here/rust/Cargo.toml"
install -m 755 "$build/rust/release/chat-relay" "$build/rust/release/twitch-info" "$dest/data/"
# Installs from before the Rust port may still hold the Python helpers.
rm -f "$dest/data/chat-relay.py" "$dest/data/twitch-info.py"

# The plugin was called obs-twitch-chat-dock before the stream-info dock.
rm -rf "$HOME/.config/obs-studio/plugins/obs-twitch-chat-dock"

echo "installed: $dest"
