#!/usr/bin/env python3
"""Twitch stream-info helper for the OBS dock.

Qt's socket stack never completes a connect on this machine, so the dock runs
this instead. Every command prints one JSON object per line and ends with
{"event": "done"}.

  state                    current title/category/tags, or what's missing
  set-client --id ID       store the app's client id
  login                    device-code flow: prints the code, then the result
  save --title T --category C --tags "a,b"
"""
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

SCOPES = "channel:manage:broadcast"
OAUTH = "https://id.twitch.tv/oauth2"
API = "https://api.twitch.tv/helix"


def emit(obj):
    print(json.dumps(obj), flush=True)


def config_path():
    base = os.environ.get("XDG_CONFIG_HOME") or os.path.expanduser("~/.config")
    return os.path.join(base, "obs-studio", "twitch-info.json")


def load():
    try:
        with open(config_path(), encoding="utf-8") as handle:
            return json.load(handle)
    except (OSError, ValueError):
        return {}


def store(cfg):
    path = config_path()
    os.makedirs(os.path.dirname(path), exist_ok=True)
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as handle:
        json.dump(cfg, handle, indent=1)
    os.replace(tmp, path)
    os.chmod(path, 0o600)


def call(method, url, headers=None, body=None, form=None):
    data = None
    headers = dict(headers or {})
    if body is not None:
        data = json.dumps(body).encode()
        headers["Content-Type"] = "application/json"
    elif form is not None:
        data = urllib.parse.urlencode(form).encode()
        headers["Content-Type"] = "application/x-www-form-urlencoded"
    request = urllib.request.Request(url, data=data, headers=headers, method=method)
    try:
        with urllib.request.urlopen(request, timeout=25) as response:
            raw = response.read()
            return response.status, (json.loads(raw) if raw else {})
    except urllib.error.HTTPError as error:
        raw = error.read()
        try:
            return error.code, json.loads(raw)
        except ValueError:
            return error.code, {"message": raw.decode("utf-8", "replace")}


def twitch_headers(cfg):
    return {"Client-Id": cfg["client_id"], "Authorization": "Bearer " + cfg["access_token"]}


def message(payload):
    return (payload or {}).get("message") or json.dumps(payload)


def logged_in(cfg):
    return bool(cfg.get("access_token")) and cfg.get("expires_at", 0) > time.time() + 30


def channel(cfg):
    status, payload = call("GET", API + "/channels?broadcaster_id=" + cfg["user_id"], twitch_headers(cfg))
    if status != 200:
        raise RuntimeError(message(payload))
    return payload["data"][0]


def cmd_state():
    cfg = load()
    if not cfg.get("client_id"):
        emit({"event": "need_client"})
        return
    if not logged_in(cfg):
        emit({"event": "need_login"})
        return
    info = channel(cfg)
    emit(
        {
            "event": "state",
            "login": cfg.get("login", ""),
            "title": info.get("title", ""),
            "category": info.get("game_name", ""),
            "tags": info.get("tags", []),
        }
    )


def cmd_set_client(client_id):
    cfg = load()
    if cfg.get("client_id") != client_id:
        cfg.pop("access_token", None)
        cfg.pop("expires_at", None)
        cfg.pop("user_id", None)
        cfg.pop("login", None)
    cfg["client_id"] = client_id
    store(cfg)
    cmd_state()


def cmd_login():
    cfg = load()
    client_id = cfg.get("client_id")
    if not client_id:
        emit({"event": "need_client"})
        return

    status, device = call("POST", OAUTH + "/device", form={"client_id": client_id, "scopes": SCOPES})
    if status != 200:
        emit({"event": "error", "message": message(device)})
        return

    emit(
        {
            "event": "code",
            "user_code": device["user_code"],
            "verification_uri": device.get("verification_uri", "https://www.twitch.tv/activate"),
        }
    )

    interval = max(1, device.get("interval", 5))
    deadline = time.time() + device.get("expires_in", 1800)
    while time.time() < deadline:
        time.sleep(interval)
        status, token = call(
            "POST",
            OAUTH + "/token",
            form={
                "client_id": client_id,
                "scopes": SCOPES,
                "device_code": device["device_code"],
                "grant_type": "urn:ietf:params:oauth:grant-type:device_code",
            },
        )
        if status == 200:
            cfg.update(
                access_token=token["access_token"],
                expires_at=time.time() + token.get("expires_in", 0),
                refresh_token=token.get("refresh_token", ""),
            )
            status, users = call("GET", API + "/users", twitch_headers(cfg))
            if status != 200 or not users.get("data"):
                emit({"event": "error", "message": message(users)})
                return
            cfg["user_id"] = users["data"][0]["id"]
            cfg["login"] = users["data"][0]["display_name"]
            store(cfg)
            cmd_state()
            return

        text = (message(token) or "").lower()
        if "slow_down" in text:
            interval += 5
        elif "authorization_pending" in text:
            continue
        elif "expired" in text or "invalid" in text:
            break
        else:
            emit({"event": "error", "message": message(token)})
            return

    emit({"event": "error", "message": "login timed out"})


def resolve_category(cfg, wanted, current):
    wanted = wanted.strip()
    if not wanted:
        return None
    if wanted.lower() == (current.get("game_name") or "").lower():
        return current.get("game_id", "")
    status, payload = call(
        "GET",
        API + "/search/categories?first=10&query=" + urllib.parse.quote(wanted),
        twitch_headers(cfg),
    )
    if status != 200:
        raise RuntimeError(message(payload))
    games = payload.get("data", [])
    for game in games:
        if game["name"].lower() == wanted.lower():
            return game["id"]
    if not games:
        raise RuntimeError('no Twitch category matches "%s"' % wanted)
    return games[0]["id"]


def parse_tags(raw):
    tags = [tag.strip() for tag in raw.split(",") if tag.strip()]
    if len(tags) > 10:
        raise RuntimeError("Twitch allows at most 10 tags")
    for tag in tags:
        if len(tag) > 25:
            raise RuntimeError('tag "%s" is longer than 25 characters' % tag)
        if " " in tag:
            raise RuntimeError('tag "%s" contains a space' % tag)
    return tags


def cmd_save(title, category_name, raw_tags):
    cfg = load()
    if not cfg.get("client_id"):
        emit({"event": "need_client"})
        return
    if not logged_in(cfg):
        emit({"event": "need_login"})
        return

    current = channel(cfg)
    body = {}
    if title is not None:
        if not title.strip():
            raise RuntimeError("the title cannot be empty")
        body["title"] = title.strip()
    if category_name is not None:
        game_id = resolve_category(cfg, category_name, current)
        if game_id is not None:
            body["game_id"] = game_id
    if raw_tags is not None:
        body["tags"] = parse_tags(raw_tags)

    if not body:
        cmd_state()
        return

    status, payload = call(
        "PATCH",
        API + "/channels?broadcaster_id=" + cfg["user_id"],
        twitch_headers(cfg),
        body=body,
    )
    if status not in (200, 204):
        raise RuntimeError(message(payload))
    cmd_state()


def option(args, name):
    return args[args.index(name) + 1] if name in args else None


def main():
    args = sys.argv[1:]
    command = args[0] if args else "state"
    try:
        if command == "state":
            cmd_state()
        elif command == "set-client":
            cmd_set_client(option(args, "--id") or "")
        elif command == "login":
            cmd_login()
        elif command == "save":
            cmd_save(option(args, "--title"), option(args, "--category"), option(args, "--tags"))
        else:
            emit({"event": "error", "message": "unknown command " + command})
    except Exception as error:  # noqa: BLE001 - reported to the dock
        emit({"event": "error", "message": str(error)})
    finally:
        emit({"event": "done"})


if __name__ == "__main__":
    main()
