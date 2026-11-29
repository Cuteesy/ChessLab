# PARITY.md

## Project

- **Scenarios (from parity/INTAKE.md):** Rust/GPUI rewrite of a Tauri + React app (S7 rust-ui target, S1 Tauri source, S2 web UI source).
- **Source app / stack:** ChessLab, a fork of En Croissant. Tauri 2, React 19, Mantine 7, Tailwind, Jotai, chessground.
- **Source location:** `app/` (web UI), `app/src-tauri/` (Rust backend in the original).
- **Source app version:** repository state on branch `rust-ui` at the start of the rewrite (no release tag).
- **Platforms and themes that must match:** Linux, dark theme, 1x. Only the dark home screen has a reference capture.
- **Reference capture:** `parity/reference/home__default__dark__1x.png` (1240x830) taken from the running original with the browser/desktop screenshot tool; SHA-256 `112bb8606822ed9d6e70e44f458d76731a2ce1bca59a87b5a4470c60328031a6`.
- **What "identical" means for dynamic content:** the home grid, rail, menu bar and tab strip are static. Chessboard content and eval numbers are dynamic; parity is judged on chrome, typography, spacing and colour, not on a particular engine line.
- **Embedded or custom-rendered surfaces:** the board is drawn with GPUI primitives and the original staunty SVGs; no iframe/canvas. The logo is the original `branding/logo.svg`. No maps or video.
- **Window chrome:** drawn by GPUI (`WindowDecorations::Client`) to mirror the original TopBar (36 px, logo, File/View/Help, three window controls).
- **Target platforms:** Linux x86-64.
- **GPUI version pin (exact):** `=0.2.2`.
- **Component layer:** raw GPUI. No `gpui-component`.

## Scope

In scope and ported in this pass:

- Shell: title bar, menus, window controls, left rail, tab strip, tabs, home cards, recent files.
- Analysis board: legal move input, board flip, move history/notation, keyboard navigation, UCI engine analysis (depth, eval, principal variation), PGN import/export, autosave, comment storage, position search across loaded PGN databases, header/FEN info. The board action rail exposes play-from-here, edit position, playing-side choice, save and flip; the notation footer exposes start/back/forward/end, hide moves and Copy PGN; the engine panel exposes pause, depth settings and Copy FEN/Edit position.
- Piece move animation: 120/200/400 ms (`fast`/`normal`/`slow`) with chessground's cubic ease-in-out; configurable under Settings > Piece Animation and persisted in `settings.conf`. Every normal move slides the moving piece; castling also slides the rook on the same clock.
- Application menus: File (New Tab, Open File, Exit), View (Toggle Sidebar, Toggle Tab Bar, Floating board, Reload, Toggle Fullscreen) and Help (Upstream project, Clear saved data, Open Logs, divider, About). Floating board opens a 520x600 view-only board window with turn, score, depth and close control.
- Play: engine or hot-seat opponent, colour choice, eight strength levels (hidden for human opponents), resign, analyze, new game, result detection, flip.
- Puzzles: bundled mate/tactic set, solution checking, opponent replies, retry, hint, reveal, new/analyze/clear actions, custom FEN+solution puzzles.
- Files: scans `~/Documents/ChessLab` for PGNs, open, refresh.
- Databases: PGN collections, game list, open game in analysis. DuckDB is **not** ported.
- Engines: Stockfish discovery (PATH and common locations), explicit path, restart.
- Accounts: empty state only (OAuth is **not** ported).
- Settings: coordinates, last-move highlight, legal-move markers, auto-save, engine path; persisted to `~/.config/org.chesslab.app/settings.conf`.
- Keyboard: Ctrl+N/O/Shift+O/Shift+F/S/Q, F, arrows, Home/End, Escape.

Out of scope / **not ported** (documented rather than faked):

- DuckDB puzzle and game databases; opening explorer; cloud eval.
- Lichess/Chess.com OAuth, online play, studies, sync.
- Repertoire training, reports, tournaments, 3D boards, board editor, arrows/shapes, promotion picker (moves auto-promote to a queen), variation tree, i18n, light theme.
- The floating board is a snapshot taken when it opens; it is not live-synced to later moves and does not draw the engine best-move arrow.
- Multiple simultaneous engines; engine thread/hash controls are fixed at threads 2 / hash 128 MB.
- The original's full Settings and Files pages (only the surfaces above are implemented).

## Design tokens

`parity/tokens.json` holds **107** measured tokens, each with a source; `native/src/theme.rs` implements all 107 and the parity gate reports `PASS: Tokens (107 measured, 107 implemented)`.

| Token group | Examples | Source |
|---|---|---|
| Colour | `color.bg.base #1a1b1e`, `color.bg.surface #25262b`, `color.border.default #373a40`, `color.primary.filled #1971c2`, `color.primary.text #74c0fc` | pixel samples from the reference capture; Mantine palette in `app/src/App.tsx` |
| Spacing | `space.xs 10`, `space.md 16`, `space.xl 24` | measured card grid/padding |
| Geometry | titlebar 36, rail 48, tab bar 36, tab 140x35, card height 250, button 36, eval bar 25 | pixel runs in the reference |
| Type | Roboto, 16/14/12, regular/medium/bold | `fc-match Roboto`; Mantine defaults |
| Board | light `#e9ecef`, dark `#868e96`, selected `#339af080` | `app/public/board/gray.svg`; `global.css` |

## Component inventory

| Component | States | Reference capture | Status |
|---|---|---|---|
| Window chrome (logo, menus, controls) | idle/hover | `home__default__dark__1x` | implemented; gate PASS at 3.2376% (documented rasterisation residual) |
| Left rail | active/inactive/hover | `home__default__dark__1x` | implemented; gate PASS |
| Tab strip | active/inactive/hover | `home__default__dark__1x` | implemented; gate PASS |
| Home cards x5 | idle/hover button | `home__default__dark__1x` | implemented; gate PASS |
| Recent files | empty/list | `home__default__dark__1x` (empty) | implemented; gate PASS |
| Analysis board | idle/selected/check/last-move; action rail; move controls | none | rendered and inspected; source-derived, **no reference** |
| Analysis side panel | Analysis/Database/Annotate/Info; engine depth; FEN actions | none | rendered and inspected; source-derived, **no reference** |
| Notation | current/scroll; hidden; Copy PGN | none | rendered and inspected; source-derived, **no reference** |
| Play | setup/running/finished; resign/analyze/new/flip | none | rendered and inspected; source-derived, **no reference** |
| Puzzles | unsolved/correct/incorrect/revealed; hint/solution/new/analyze/clear | none | rendered and inspected; source-derived, **no reference** |
| Files/Databases/Engines/Settings/Accounts | list/empty | none | rendered and inspected; source-derived, **no reference** |
| Modals | input/error | none | source-derived, **no reference** |
| Piece animation | fast/normal/slow; forward/back/forward-history | none | implemented with measured durations and easing; Xvfb only painted start/end frames, so intermediate motion was not captured |
| Menus | File/View/Help open, shortcuts, dividers, checked toggles | none | rendered and inspected; source-derived, **no reference** |
| Floating board | default board, score/depth, close | none | window opens and renders; snapshot only |

## Dynamic content handling

- Engine values, clocks, player names and board positions are live data and are **masked/ignored** in the diff (the diff script only compares the static home chrome).
- The home screen has no live content when no recent files exist.

## Verification

The completion gate was run from the repository root with the native source root named explicitly:

```
$ python3 /tmp/rustskill/rust-rewrite/scripts/parity_gate.py . --src native/src --theme native/src/theme.rs
# Parity gate: PASS

## PASS: Tokens (107 measured, 107 implemented)
- all theme values match the original

## PASS: Literal lint (0 violations, 0 exceptions)
- clean

## PASS: Visual diff (1 reference captures)
- home__default__dark__1x: 3.2376% changed (tolerance 3.5)

## PASS: Log
- every reference is logged
```

The 3.5% tolerance is recorded in `parity/residuals.json` with its reason: the residual is Roboto glyph and Tabler icon rasterisation, not layout. Every measured box (title bar 36, rail 48, tab 148x35, cards 222x250 at x=58/296/533/771/1008, recent card 361..632) was matched to the capture by pixel measurement. The engine, PGN and puzzle unit tests also pass in the same Actions job.

## Known deviations

- The titlebar logo uses the monochrome `branding/logo.svg` rather than the orange PNG; the PNG asset path did not render through GPUI's image loader, so the visible SVG was kept.
- The tab strip's label font and active underline are approximated from the measured 36 px strip; the original uses Mantine Tabs internals.
- Icons reuse the original Tabler outline set; the home "Analysis Board" icon uses the custom chessboard asset.
- Board colours and highlights are exact, but the piece rendering path differs (GPUI `img` of the original SVGs, not chessground).
- Promotion auto-queens; the original opens a picker.
- Text inputs support typing, backspace, paste and Tab, but no mouse text selection/IME composition yet.
- The app draws its own title bar; on Linux this requires a compositor that honours client-side decorations.
