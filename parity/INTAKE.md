# Intake: /home/max/Desktop/GitHub/chesslab

## rust-ui: S7 Existing Rust UI (egui/iced/slint/dioxus) to GPUI
- Spec source: The running Rust app is the spec; capture it, port component by component. Logic and state can often be kept.
- Tools: screenshots + scripts/sample_colors.py

## tauri: S1 Webview shell (Tauri/Electron)
- Spec source: Frontend is the spec. Run the dev server with Tauri/Electron IPC mocked; also capture the real window on each target OS because the system webview renders differently from Chromium.
- Tools: scripts/extract_web.py + scripts/draft_tokens.py --css

## web: S2 Web app (SPA/SSR, possibly behind login)
- Spec source: Run it with deterministic fixture data; capture at fixed viewports.
- Tools: scripts/extract_web.py + scripts/draft_tokens.py --css

## Notes
- web framework: react
- Tauri dev URL: http://localhost:1420 (run the frontend dev server and point extract_web.py at it)
- web framework: react
- Tauri dev URL: http://localhost:1420 (run the frontend dev server and point extract_web.py at it)

## Always read
- references/scenarios.md (cross-cutting cases: dynamic content, canvas/video, auth, i18n, scale, partial rewrites)
- references/anti-slop.md

## Ask the user before building (answers go in PARITY.md)
1. Which platforms must match (macOS/Windows/Linux/mobile)? Which themes and window sizes?
2. Which screens and states are in scope? Anything intentionally dropped?
3. Can the original be run, and with what data/login? If not, send screenshots/Figma of every state.
4. Fonts and icon files: where are they, and are they licensed for embedding?
5. What does 'identical' mean for dynamic parts (live data, video, maps, charts, animations)? Mask them, or fixture them?
6. Keep, replace or call into existing logic/backend (e.g. Tauri commands)?

Images found: 217
