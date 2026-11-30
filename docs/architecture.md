# Architecture Notes

## Workspace Crates

- `crates/shotify-core`: pure-Rust rendering and math layer (canvas layout, gradients, procedural blob backgrounds, wallpapers, drop shadows, 3D perspective homography, palette extraction, and scene composition).
- `crates/shotify-annotate`: vector/raster annotation engine (pen strokes, arrows, rectangles, ellipses, numbered step badges, text layout, hit-testing, undo/redo, and RGBA overlay rendering).
- `crates/shotify-export`: export pipeline (`execute_export`), high-DPI rasterization, PNG/JPEG/WebP encoding, transparent edge seam trimming, watermark pill compositing, clipboard copy, and autosave file naming.
- `crates/shotify-app`: native Iced (`0.13`) desktop application (`shotify-rust` binary):
  - `views/`: top-level views (`editor`, `capture_overlay`, `settings`).
  - `widgets/`: reusable UI controls (`sidebar`, `canvas_viewport`, `editor_canvas`, `annotation_toolbar`, `backgrounds_panel`, `export_footer`, `preset_selector`, `preset_dialog`, `window_controls`, `icons`, `color_picker`, `slider`, `wallpaper_grid`).
  - `config/`: TOML settings, built-in and user presets, and legacy WebKit storage migration.
  - `platform/`: desktop integrations (system tray, global shortcuts via `global-hotkey` / XDG Portal, autostart, single-instance IPC, vibrancy, system font discovery, update checks).
- `crates/fast-sctk-adwaita`: zero-subprocess `sctk-adwaita` shim patched via `[patch.crates-io]` for fast Wayland startup.

## Rendering & Export Flow

1. User edits and viewport previews drive `ShotifyApp` state transitions (`state.rs`, `update.rs`).
2. `shotify-core::compose_screenshot_scene` frames the screenshot card, OS chrome, shadows, tilt, and background into an RGBA image.
3. `shotify-annotate` renders vector/freehand/text annotations onto the scene.
4. On export, `shotify-export::execute_export` rasterizes at the requested scale (`1x`/`2x`/`3x` or target width), applies seam trimming and optional watermark, encodes PNG/JPEG/WebP, and writes to clipboard or disk.
