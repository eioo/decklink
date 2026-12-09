#!/usr/bin/env bash
set -euo pipefail
: "${STEAM_API_KEY:?Set STEAM_API_KEY}"
output=${1:-games.txt}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cursor=0
page=0
: > "$work/all"
while :; do
  page=$((page+1))
  (( page <= 100 )) || { echo 'Too many pages' >&2; exit 1; }
  curl -fsS --retry 3 --connect-timeout 30 --max-time 180 \
    --get 'https://api.steampowered.com/IStoreService/GetAppList/v1/' \
    --data-urlencode "key=$STEAM_API_KEY" \
    --data-urlencode 'include_games=true' \
    --data-urlencode 'include_dlc=false' \
    --data-urlencode 'include_software=false' \
    --data-urlencode 'include_videos=false' \
    --data-urlencode 'include_hardware=false' \
    --data-urlencode 'max_results=50000' \
    --data-urlencode "last_appid=$cursor" -o "$work/page.json"
  jq -e '.response.apps | type == "array"' "$work/page.json" >/dev/null
  jq -r '.response.apps[] | select(.name != null and .name != "") |
    "\(.appid):\(.name | gsub("[[:cntrl:]]"; " ") | gsub(" +"; " "))"' "$work/page.json" >> "$work/all"
  echo "Fetched page $page" >&2
  more=$(jq -r '.response.have_more_results // false' "$work/page.json")
  [[ "$more" == false ]] && break
  [[ "$more" == true ]] || exit 1
  next=$(jq -er '.response.last_appid' "$work/page.json")
  [[ "$next" =~ ^[0-9]+$ ]] && (( next > cursor )) || exit 1
  cursor=$next
  sleep 1
done
LC_ALL=C sort -t ':' -k1,1n "$work/all" > "$work/sorted"
[[ -s "$work/sorted" ]]
mv "$work/sorted" "$output"
