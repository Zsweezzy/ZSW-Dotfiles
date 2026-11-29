#!/usr/bin/env python3
"""Read-only Twitch chat relay for the OBS dock.

Prints one message per line as "<color>\\t<name>\\t<text>" and reconnects on
its own. Qt's socket stack never completes a connect on this machine, so the
dock shells out to this instead of using QSslSocket.
"""
import socket
import ssl
import sys
import time

CHANNEL = sys.argv[1] if len(sys.argv) > 1 else "zsweezzy"


def clean(value):
    return value.replace("\\s", " ").replace("\t", " ").replace("\r", " ").replace("\n", " ")


def parse(line):
    color = "#9147FF"
    name = ""
    rest = line
    if rest.startswith("@"):
        tags, _, rest = rest[1:].partition(" ")
        for tag in tags.split(";"):
            key, _, value = tag.partition("=")
            if key == "color" and value:
                color = value
            elif key == "display-name" and value:
                name = clean(value)
    if " PRIVMSG " not in rest:
        return None
    prefix, _, body = rest.partition(" PRIVMSG ")
    text = body.split(":", 1)[1] if ":" in body else ""
    if not name:
        name = prefix.lstrip(":").split("!", 1)[0]
    return color, clean(name), clean(text)


def run():
    context = ssl.create_default_context()
    with socket.create_connection(("irc.chat.twitch.tv", 6697), timeout=20) as raw:
        with context.wrap_socket(raw, server_hostname="irc.chat.twitch.tv") as sock:
            sock.sendall(
                b"NICK justinfan%d\r\nCAP REQ :twitch.tv/tags twitch.tv/commands\r\nJOIN #%s\r\n"
                % (int(time.time()) % 100000, CHANNEL.encode())
            )
            print("status\t\tconnected to #%s" % CHANNEL, flush=True)
            # Twitch pings every few minutes; a shorter read timeout would
            # reconnect on a quiet channel for no reason.
            sock.settimeout(600)
            buffer = b""
            while True:
                chunk = sock.recv(8192)
                if not chunk:
                    raise ConnectionError("closed")
                buffer += chunk
                while b"\n" in buffer:
                    line, buffer = buffer.split(b"\n", 1)
                    line = line.decode("utf-8", "replace").strip()
                    if line.startswith("PING"):
                        sock.sendall(b"PONG" + line[4:].encode() + b"\r\n")
                        continue
                    if line.endswith(" RECONNECT"):
                        raise ConnectionError("reconnect requested")
                    parsed = parse(line)
                    if parsed:
                        print("%s\t%s\t%s" % parsed, flush=True)


while True:
    try:
        run()
    except Exception as error:  # noqa: BLE001 - keep retrying whatever happened
        print("status\t\t%s" % clean(str(error)), flush=True)
        time.sleep(5)
