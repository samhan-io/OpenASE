"""Generate and validate the PC edition inventory without network access."""
import argparse
from collections import Counter
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read_json(path):
    return json.loads((ROOT / path).read_text(encoding="utf-8"))


def support(game):
    if game.get("protocol"):
        return "servers"
    if game.get("join"):
        return "direct launch"
    if game["id"] == "ase-rise-of-nations":
        return "in game"
    return {"lan": "LAN", "local": "local play", "in_game": "in game", "retired": "retired service",
            None: "catalog only"}[game.get("multiplayer")]


# Some store packages install a distinct multiplayer client or use a shared launcher.
STORE_APP = {202990: 202970, 47830: 47790, 1938090: 1962663}


def title_link(game):
    name = game["name"]
    app = game.get("steam_appid")
    if not app:
        return name
    return f"[{name}](https://store.steampowered.com/app/{STORE_APP.get(app, app)}/)"


def inventory(games, manifest):
    series = manifest["series"]
    review = manifest["review"]
    assigned = Counter(i for ids in series.values() for i in ids)
    expected = Counter(g["id"] for g in games)
    errors = sorted(i for i in assigned.keys() | expected.keys()
                    if assigned[i] != 1 or expected[i] != 1)
    if errors:
        raise SystemExit(f"Each game needs exactly one series. Check {errors}")
    if review.keys() - series.keys() or not all(series.values()):
        raise SystemExit("Unknown or empty series")
    apps = {str(g["steam_appid"]) for g in games if g.get("steam_appid")}
    apps.update(str(store) for client, store in STORE_APP.items() if str(client) in apps)
    by_id = {g["id"]: g for g in games}
    count = sum(map(len, review.values()))
    lines = [
        "# PC multiplayer editions", "",
        f"{len(games)} entries in {len(series)} series. {count} Steam titles to review.",
        "The servers label covers queries or listings. A listing alone does not establish",
        "that a client can join. Other labels describe how to start multiplayer or indicate",
        "that the entry is for reference. See [connection notes](MULTIPLAYER.md).", "",
        "Review started 2026-12-18 with title comparisons against",
        "[GameDig](https://github.com/gamedig/node-gamedig/blob/master/lib/games.js)",
        "and the [master server list](https://github.com/dgibbs64/Master-Server-List).",
        "Steam multiplayer search covered a subset of the series. Review links are leads",
        "for manual review of editions, aliases and service availability. A blank review",
        "column does not imply complete coverage. See [how to update](CONTRIBUTING.md).", "",
        "| Series | Catalog editions and support | To review |",
        "| --- | --- | --- |",
    ]
    for name in sorted(series, key=str.casefold):
        entries = sorted((by_id[i] for i in series[name]), key=lambda g: g["name"].casefold())
        titles = [f"{title_link(g)} ({support(g)})" for g in entries]
        links = []
        for app, title in review.get(name, {}).items():
            if not app.isdecimal() or app in apps:
                raise SystemExit(f"Invalid or already cataloged Steam app {app}")
            links.append(f"[{title}](https://store.steampowered.com/app/{app}/)")
        cells = [name, "<br>".join(titles), "<br>".join(links)]
        lines.append("| " + " | ".join(s.replace("|", r"\|") for s in cells) + " |")
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail on an outdated report")
    args = parser.parse_args()
    games = [g for name in ("games", "legacy_games", "additional_games", "multiplayer_games")
             for g in read_json(f"rust/src/{name}.json")]
    report = inventory(games, read_json("tools/editions.json"))
    path = ROOT / "EDITIONS.md"
    if args.check:
        if path.read_text(encoding="utf-8") != report:
            raise SystemExit("Run python tools/check_editions.py and commit EDITIONS.md")
    else:
        path.write_bytes(report.encode("utf-8"))
    print(report.splitlines()[2])


if __name__ == "__main__":
    main()
