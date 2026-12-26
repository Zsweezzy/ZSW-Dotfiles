#!/usr/bin/env python3
"""Current 100%-off games from Steam and Epic Games, as one JSON object.

Steam has no "free promotions" endpoint, so the store search is queried and
only the 100%-off rows are kept from the returned HTML. Epic's backend returns
JSON with current and upcoming promotions. A failing store must not hide the
other one, so each is fetched in its own try block.
"""

import hashlib
import html
import json
import os
import re
import urllib.request
from datetime import datetime, timezone
from pathlib import Path
from urllib.parse import urlparse

HEADERS = {"User-Agent": "Mozilla/5.0 (X11; Linux x86_64) zsw-freegames/1.0"}

STEAM_URL = (
    "https://store.steampowered.com/search/results/?query&start=0&count=100"
    "&maxprice=free&specials=1&infinite=1&json=1&category1=998"
)
EPIC_URL = (
    "https://store-site-backend-static.ak.epicgames.com/freeGamesPromotions"
    "?locale=de-DE&country=DE&allowCountries=DE"
)
EPIC_STORE = "https://store.epicgames.com/de"


def fetch(url):
    request = urllib.request.Request(url, headers=HEADERS)
    with urllib.request.urlopen(request, timeout=20) as response:
        return response.read()


def fetch_text(url):
    return fetch(url).decode("utf-8", "replace")


def cache_dir():
    base = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache")
    path = base / "zsw-freegames"
    path.mkdir(parents=True, exist_ok=True)
    return path


def local_image(url, cache):
    """QML's Image cannot fetch remote URLs in plasmashell here, so cache to disk."""
    if not url:
        return ""
    digest = hashlib.sha1(url.encode()).hexdigest()
    suffix = Path(urlparse(url).path).suffix.lower()
    if suffix not in (".jpg", ".jpeg", ".png", ".webp", ".gif"):
        suffix = ".jpg"
    target = cache / (digest + suffix)
    if not target.exists() or target.stat().st_size == 0:
        try:
            data = fetch(url)
        except Exception:
            return ""
        if not data:
            return ""
        temp = target.with_name(target.name + ".tmp")
        temp.write_bytes(data)
        os.replace(temp, target)
    return target.as_uri()


def steam_games(cache):
    rows = json.loads(fetch_text(STEAM_URL)).get("results_html", "")
    games = []
    for row in re.split(r'(?=<a href=")', rows):
        link = re.search(r'href="([^"]+)"', row)
        title = re.search(r'<span class="title">([^<]+)</span>', row)
        discount = re.search(r'data-discount="(\d+)"', row)
        price = re.search(r'data-price-final="(\d+)"', row)
        image = re.search(r'<img src="([^"]+)"', row)
        if not (link and title and discount):
            continue
        if discount.group(1) != "100" or (price and price.group(1) != "0"):
            continue
        games.append({
            "store": "Steam",
            "title": html.unescape(title.group(1)),
            "url": html.unescape(link.group(1)).split("?")[0],
            "image": local_image(html.unescape(image.group(1)) if image else "", cache),
        })
    return games


def free_offer(offer_groups):
    for group in offer_groups or []:
        for offer in group.get("promotionalOffers") or []:
            if offer["discountSetting"]["discountPercentage"] == 0:
                return offer
    return None


def epic_games(cache):
    elements = json.loads(fetch_text(EPIC_URL))["data"]["Catalog"]["searchStore"]["elements"]
    current, upcoming = [], []
    for element in elements:
        promotions = element.get("promotions") or {}
        now = free_offer(promotions.get("promotionalOffers"))
        later = free_offer(promotions.get("upcomingPromotionalOffers"))
        if not (now or later):
            continue
        # productSlug is the store page, but Epic puts the literal string "[]"
        # in it for placeholders such as the holiday mystery games.
        slug = element.get("productSlug")
        if not slug or slug.startswith("["):
            slug = element.get("urlSlug")
        game = {
            "store": "Epic",
            "title": element["title"],
            "url": f"{EPIC_STORE}/p/{slug}" if slug else f"{EPIC_STORE}/free-games",
            "image": local_image(next((image["url"] for image in element.get("keyImages") or []
                                     if image["type"] in ("OfferImageWide", "DieselStoreFrontWide")), ""), cache),
        }
        if now:
            current.append({**game, "ends": now["endDate"]})
        else:
            upcoming.append({**game, "starts": later["startDate"]})
    return current, upcoming


def main():
    cache = cache_dir()
    result = {"games": [], "upcoming": [], "errors": []}
    try:
        result["games"] += steam_games(cache)
    except Exception as error:
        result["errors"].append(f"Steam: {error}")
    try:
        current, upcoming = epic_games(cache)
        result["games"] += current
        result["upcoming"] += upcoming
    except Exception as error:
        result["errors"].append(f"Epic: {error}")
    keep = {Path(urlparse(game["image"]).path).name for game in result["games"] + result["upcoming"]
            if game["image"].startswith("file://")}
    for file in cache.iterdir():
        if file.is_file() and file.name not in keep:
            try:
                file.unlink()
            except OSError:
                pass
    result["updated"] = datetime.now(timezone.utc).astimezone().isoformat(timespec="seconds")
    print(json.dumps(result, ensure_ascii=False))


if __name__ == "__main__":
    main()
