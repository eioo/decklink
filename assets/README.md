# DeckLink — Assets

DeckLink is a lightweight desktop application project for discovering local games, adding them to Steam and selecting SteamGridDB artwork. Steam Deck and Linux are the initial focus. These assets describe the project, not a released feature set.

## Assets
- `logos/`: horizontal and stacked lockups; dark-background, light-background, white and black variants, SVG and PNG.
- `symbols/`: standalone Orbit Refined marks, including the unchanged original SVG.
- `app-icons/`: transparent and rounded-tile icons, PNG sizes 16–1024, plus ICO and ICNS.
- `social/`: avatar, GitHub social preview, Open Graph card and banner, SVG and PNG.
- `brand/`: usage guidance and design tokens.

Use the horizontal dark variant on dark surfaces and light variant on light surfaces. The monochrome variants have transparent chain cutouts. SVG wordmarks are outlined using Inter Display Bold; no font files are required.

For Tauri, use the 1024px transparent PNG as the input to `bunx tauri icon path/to/1024.png` in your configured project, and verify platform-specific generated assets before shipping.

DeckLink is an independent project. Do not imply endorsement or affiliation with Valve, Steam or SteamGridDB. Trademark clearance has not been performed.
