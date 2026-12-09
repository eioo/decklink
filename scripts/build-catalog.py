import hashlib
import json
import os
import re
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

src = Path(sys.argv[1])
out = Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
raw = src.read_bytes().decode("utf-8", errors="strict")
if not raw.endswith("\n") or "\r" in raw or "\0" in raw:
    raise ValueError("Invalid canonical catalog")
previous = 0
lines = []
for line in raw[:-1].split("\n"):
    key, name = line.split(":", 1)
    if (
        not re.fullmatch(r"[1-9][0-9]*", key)
        or not name.strip()
        or any(ord(character) < 32 or ord(character) == 127 for character in name)
    ):
        raise ValueError("Invalid catalog row")
    appid = int(key)
    if not previous < appid <= 0xFFFFFFFF:
        raise ValueError("Duplicate, unsorted or out-of-range App ID")
    lines.append(f"{appid - previous}:{name}\n")
    previous = appid

minimum = int(os.environ.get("MIN_GAMES", "100000"))
previous_count = int(os.environ.get("PREVIOUS_COUNT", "0"))
if len(lines) < minimum or len(lines) < previous_count * 0.90:
    raise ValueError("Suspiciously small catalog; review before publishing")

delta = "".join(lines).encode("utf-8")
compressed = subprocess.run(
    ["brotli", "-q", "11", "-c"], input=delta, stdout=subprocess.PIPE, check=True
).stdout
assert (
    subprocess.run(
        ["brotli", "-d", "-c"], input=compressed, stdout=subprocess.PIPE, check=True
    ).stdout
    == delta
)


def sha(value: bytes) -> str:
    return hashlib.sha256(value).hexdigest()


manifest = {
    "schemaVersion": 1,
    "format": "steam-appid-delta-text-v1",
    "compression": "brotli",
    "generatedAt": datetime.now(timezone.utc).isoformat(),
    "count": len(lines),
    "file": "games.delta.txt.br",
    "compressedBytes": len(compressed),
    "deltaBytes": len(delta),
    "compressedSha256": sha(compressed),
    "deltaSha256": sha(delta),
}
(out / manifest["file"]).write_bytes(compressed)
(out / "manifest.json").write_text(
    json.dumps(manifest, indent=2) + "\n", encoding="utf-8"
)
(out / "index.html").write_text(
    '<!doctype html><meta charset="utf-8">'
    "<title>DeckLink Steam catalog cache</title>"
    "<p>Application-specific Steam game catalog cache. "
    'Source: <a href="https://steamcommunity.com/dev/apiterms">Steam Web API</a>. '
    "Independent project; not endorsed by Valve.</p>",
    encoding="utf-8",
)
print(
    f"{len(lines):,} games; {len(delta):,} delta bytes; {len(compressed):,} compressed bytes"
)
