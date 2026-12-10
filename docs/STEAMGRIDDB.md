# SteamGridDB artwork

Official resources: https://www.steamgriddb.com/api/v2 and https://www.steamgriddb.com/profile/preferences/api (verify account/API instructions before release).

## Authentication

Use a user-supplied API key. Rust sends `Authorization: Bearer <key>` only to the API host over HTTPS. No shared embedded credential, no secret in Vite environment variables, repository, logs or IPC responses. Store the key in the desktop secret service when available. If it is unavailable, disclose the fallback and save an owner-only (`0600`) credentials file; do not silently persist plaintext or put the key in the artwork-selection document. The general-purpose Tauri Store plugin writes plaintext JSON and is therefore not used for the API key; it remains suitable for non-secret preferences if needed. Verify SteamOS/Flatpak/Game Mode keyring and file behavior. Provide test, replace and clear actions. Redact errors and headers.

## Endpoints

Base: `https://www.steamgriddb.com/api/v2`.

| Request | Purpose |
| --- | --- |
| `GET /search/autocomplete/{query}` | Search games by title (URL-encode query) |
| `GET /grids/game/{id}` | Portrait and landscape grid assets |
| `GET /heroes/game/{id}` | Wide backgrounds |
| `GET /logos/game/{id}` | Transparent title logos |
| `GET /icons/game/{id}` | Shortcut icons |

Verify response schemas, supported filters, pagination and usage terms against the official API. Distinguish SGDB game ID from asset ID and Steam shortcut ID. Never assume a search hit is correct; require user confirmation. Show title and available disambiguating metadata. Allow changing search query and clearing a match. No API calls on each keystroke without debounce (start at 350 ms).

## Current implementation

- The key is validated in Rust and returned only as a configured/not-configured
  status. It is saved to the system keyring when available; otherwise it is
  saved to an owner-only `artwork-credentials.json` in the app config directory
  and the Settings UI discloses that fallback. SteamOS/Flatpak/Game Mode
  credential-store validation remains open.
- Search uses the autocomplete endpoint with a 350 ms frontend debounce. A hit is
  never selected without an explicit match action.
- The five categories are fetched on demand and limited to static PNG, JPEG and
  WebP results. Returned image URLs are restricted to HTTPS SteamGridDB hosts
  (including the legacy `s3.amazonaws.com/steamgriddb/` path) before they reach
  the webview.
- Selections are stored in versioned `artwork-selections.json` under the app
  config directory. Each selection records its provider so SteamGridDB game IDs
  and Steam App IDs are never mixed. Portrait choices render in the library.
  Originals are downloaded only when a live import applies the saved selection.
- The HTTP client has bounded response size and timeouts, rejects redirects,
  maps 401/403, 404, 429 and server errors to recovery copy, and never logs the
  bearer token.

## Live Steam artwork

When Steam is running with CEF debugging, artwork is applied through
`SteamClient.Apps.SetCustomArtworkForApp` rather than writing into
`userdata/<account>/config/grid`. DeckLink follows this order:

1. Clear the existing slot with `ClearCustomArtworkForApp(appId, assetType)`.
2. Wait about 500 ms; the clear resolves before Steam finishes.
3. Set the new image as base64 with `imageType: 'png'`.
4. For a shortcut logo, write the default logo position if none exists.
5. Read the resulting artwork back where the client exposes it.

When Steam is closed, DeckLink writes the same validated and converted images
directly into `userdata/<account>/config/grid`: `<appid>p` for portrait,
`<appid>` for landscape, `<appid>_hero`, `<appid>_logo` and `<appid>_icon`.
The icon file path is stored in the shortcut's `icon` field, and a logo write
creates `<appid>.json` with Steam's default logo position only when that file is
absent. The offline import downloads all selected images before writing; a
failed slot is reported and does not remove the shortcut.

Steam asset identifiers are capsule `0`, hero `1`, logo `2`, header `3`, icon
`4`; `5` is hero blur. The icon is not library art: it is a path stored on the
shortcut and applied with `SetShortcutIcon`, and may require a restart. Official
Steam artwork includes the game's real community icon. DeckLink does not
generate an icon from a logo or cover; a selection without an icon simply
applies no icon. Rust rejects redirects, enforces HTTPS and the saved
provider host, limits image bytes, validates decoded dimensions and format, and
converts WebP to PNG before sending. A failed artwork slot must not duplicate or
remove the shortcut. See [STEAM_API_RESEARCH.md](STEAM_API_RESEARCH.md).

## Steam Store official artwork

`Use official artwork` in the game editor uses anonymous Steam PICS product
information plus Steam's public store fallback without a user key:

```text
Steam CM PICS ClientPICSProductInfoRequest (anonymous logon)
GET https://store.steampowered.com/api/storesearch/?term={query}&l=english&cc=US
GET https://api.steampowered.com/IStoreBrowseService/GetItems/v1/?input_json={...}
https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{APP_ID}/{ASSET_PATH}
https://shared.fastly.steamstatic.com/community_assets/images/apps/{APP_ID}/{ICON_HASH}.jpg
```

The Rust client accepts only an exact normalized title match and a numeric App
ID from an `app` result. It then asks Steam's anonymous PICS service once per App
ID for `common.icon`, `common.clienticon`, `common.header_image`,
`common.library_assets_full.{library_capsule,library_hero,library_logo,library_header}`
and their `image2x` variants. The complete resolved path set is cached in a
versioned, disposable document under the app cache directory and the anonymous
PICS connection is reused. The response is parsed as KeyValues rather than
assuming every field exists; English is preferred, with the first available
locale as fallback. Newer apps store each image under an opaque 40-hex
directory, so the full relative path is preserved. Higher-resolution variants
are preferred. `common.icon` supplies the community JPEG icon; the legacy
`common.clienticon` ICO is used only when the JPEG is missing and is converted
to PNG before Steam receives it.

If PICS has no metadata for a title, the client falls back to the Store browse
response, then to the legacy fixed CDN filenames (`header.jpg`,
`library_600x900.jpg`, `library_hero.jpg`, `logo.png`). Store and library images
must use `shared.fastly.steamstatic.com`; community icons accept the verified
`shared.fastly.steamstatic.com/community_assets/images/apps/` path and the legacy
`cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps/` path. App
IDs, hash directories and icon hashes are validated before the webview receives
a URL. A missing exact match reports recovery copy instead of guessing. The App
ID is never treated as a SteamGridDB game ID or Steam shortcut ID.

Downloaded originals are byte-validated and cached by URL in the app cache
directory, so reapplying the same selection does not download it again. If a
cached metadata URL returns 404, DeckLink invalidates that App ID's PICS entry,
resolves fresh paths, saves the updated selection and retries the artwork write
once. A failed image slot falls back to the neutral cover in the webview without
removing the shortcut.

## Artwork selection

Present categories: portrait (prefer 600×900), landscape (prefer 920×430), hero (prefer wide 1920×620 where available), logo and icon. These are preferences, not hard requirements. Show aspect ratio, preview and dimensions; respect safe-content filters where available and suppress animated assets in MVP. Keep existing art by default. Allow skipping each category. Use thumbnails in results and fetch originals only when selected.

## Transport and cache

Bound concurrent requests (start at 4), use timeouts and cancellation. Handle 401/403 with key guidance, 429 with Retry-After or bounded exponential backoff, 5xx with limited retry, empty results and offline operation. Avoid retries for permanent 4xx. Do not claim a fixed API quota without verification.

Download only HTTPS URLs from verified SteamGridDB asset hosts; enforce redirect host validation and never forward bearer tokens to image hosts. Enforce byte and decoded pixel limits, validate actual image format, reject SVG/active content, and convert only if needed (preserve alpha for logos/icons). Cache thumbnails and validated originals by asset identity and variant, with bounded size (proposed 256 MiB) and LRU eviction. Store downloaded Steam artwork separately from disposable cache. Never expose unrestricted local file URLs or an arbitrary URL proxy to the webview.

Check SteamGridDB usage and attribution terms; display source and author information when available. Do not bundle third-party artwork in the application or fixtures. Network access is optional and user-initiated.
