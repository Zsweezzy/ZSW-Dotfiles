# obs-twitch-dock

Two OBS docks for the `zsweezzy` channel:

- **Twitch Chat** — read-only chat, each user in their Twitch colour.
- **Stream Info** — edit the stream title, category and tags.

OBS 33.0.3 ships `obs-browser` 2.27.6, whose panel API returns null on this
machine, so *Docks → Custom Browser Docks* never appears and no browser dock
can load. Qt's own socket stack also never completes a connect here, so both
docks do their network work in two small Rust helpers:

| File | Role |
|---|---|
| `chat-dock.cpp` | OBS plugin, registers both docks, renders chat |
| `stream-info.cpp` | Stream Info form, talks to the `twitch-info` helper |
| `rust/src/bin/chat-relay.rs` | read-only IRC client (anonymous `justinfan` login) |
| `rust/src/bin/twitch-info.rs` | Twitch device login + Helix `channels` GET/PATCH |

## Build / install

```sh
./build.sh          # builds and installs into ~/.config/obs-studio/plugins
```

Restart OBS. Both docks are placed in the right column beside the preview on
every start — `SideDocks=false` in `user.ini` keeps that column out of the
bottom row. They are also in the *Docks* menu.

Needs `simde` installed — OBS's public headers include `simde/x86/sse2.h`, and
Arch only lists simde as a make-dependency of obs-studio. The helpers are Rust,
so `cargo` is needed too; `build.sh` builds them into the plugin's data dir.

## Stream Info setup (once)

OBS's own Twitch login can't do this: their OAuth app only asks for
`channel:read:stream_key`, and editing a channel needs `channel:manage:broadcast`.
So the dock uses its own Twitch app:

1. https://dev.twitch.tv/console/apps → *Register your application*.
   Any name, `OAuth Redirect URL` = `https://localhost` (Twitch rejects plain
   http now), category whatever, client type **Public** — the device flow
   sends no client secret.
2. Copy the **Client ID** (no secret needed) and paste it into the dock, then
   *Save Client ID*.
3. *Log in with Twitch* → the dock opens `twitch.tv/activate` and shows an
   8-character code. Enter it, approve, and the fields fill in.

The token lives in `~/.config/obs-studio/twitch-info.json` (mode 600). Device
flow tokens last ~60 days; when it expires the dock just shows *Log in with
Twitch* again — there is no refresh flow, because Twitch's refresh grant wants
the app secret.

Tags are comma-separated: max 10, 25 characters each, no spaces.

## Chat

Set `TWITCH_CHAT_CHANNEL` to point the relay at another channel (testing only).
