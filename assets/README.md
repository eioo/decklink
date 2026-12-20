# DeckLink — Assets

See the [brand guidelines](brand/GUIDELINES.md) for logo selection, clear space and usage.

## Assets

- `logos/`: horizontal and stacked lockups; dark-background, light-background, white and black variants, SVG and PNG.
- `symbols/`: standalone Orbit Refined marks, including the unchanged original SVG.
- `button-icons/`: Steam Deck controller button glyphs used by the controller hint band.
- `app-icons/`: transparent and rounded-tile icons, PNG sizes 16–1024, plus ICO and ICNS.
- `social/`: avatar, GitHub social preview, Open Graph card and banner, SVG and PNG.
- `brand/`: usage guidance and design tokens.

The horizontal dark variant is for dark backgrounds; the light variant is for light backgrounds. Outlined SVG wordmarks need no font files.

The release workflow packages `app-icons/transparent/256.png` as the AppImage icon and `packaging/com.eioo.decklink.desktop` as the desktop entry. Keep the icon set and packaging metadata in sync, and verify platform-specific generated assets before shipping.

DeckLink is an independent project. Do not imply endorsement or affiliation with Valve, Steam or SteamGridDB. Trademark clearance has not been performed.
