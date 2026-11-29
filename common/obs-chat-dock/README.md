# obs-chat-dock

Twitch chat as a real OBS dock, for the `zsweezzy` channel.

OBS 33.0.3 ships `obs-browser` 2.27.6, whose panel API returns null on this
machine, so *Docks → Custom Browser Docks* never appears and no browser dock
can load. Qt's own socket stack also never completes a connect here, so this
plugin does the two things that do work:

- `chat-dock.cpp` — OBS plugin that registers a `Twitch Chat` dock
  (`obs_frontend_add_dock_by_id`) and renders messages in a `QTextBrowser`.
- `chat-relay.py` — read-only IRC client (anonymous `justinfan` login) that
  prints `color<TAB>name<TAB>message` lines, reconnecting on its own.

Read-only by design: sending needs an OAuth token. Type in the popout window
(`~/.local/bin/twitch-chat`) or the browser instead.

## Build / install

```sh
./build.sh          # builds and installs into ~/.config/obs-studio/plugins
```

Restart OBS. The dock appears in the right column on first run and is part of
the saved layout afterwards; it is also in the *Docks* menu.

Needs `simde` installed — OBS's public headers include `simde/x86/sse2.h`, and
Arch only lists simde as a make-dependency of obs-studio.

Set `TWITCH_CHAT_CHANNEL` to point it at another channel (testing only).
