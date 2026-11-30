# Contributing

## Workspace Structure

- `crates/shotify-core/`: scene composition, backgrounds, gradients, shadows, 3D perspective tilt, image balancing, and layout math.
- `crates/shotify-annotate/`: annotation state, freehand strokes, geometric shapes, numbered step badges, hit-testing, and RGBA rendering.
- `crates/shotify-export/`: export rasterizer, PNG/JPEG/WebP encoding, seam trimming, watermark rendering, clipboard, and folder output.
- `crates/shotify-app/`: native Iced desktop GUI (`shotify-rust`), views, custom widgets, config/presets, and platform integrations.
- `crates/fast-sctk-adwaita/`: lightweight `sctk-adwaita` shim patched via `[patch.crates-io]` in `Cargo.toml`.
- `assets/`: embedded fonts, icons, and shadow/mockup thumbnails.

## Local Development

1. Check the workspace: `cargo check --workspace --all-targets`
2. Run the desktop app: `cargo run -p shotify-app`
3. Build release binary: `cargo build --release -p shotify-app`
4. Run all tests: `cargo test --workspace`

## Guidelines

- Keep core rendering, annotation math, and export encoding decoupled from UI widgets (`shotify-core`, `shotify-annotate`, `shotify-export`) so they stay easy to test headlessly.
- Add unit or integration tests in the corresponding crate whenever you change compositor output, annotation behavior, export sizing/encoding, or config/shortcut parsing.
- Avoid committing generated build artifacts (`target/`, `dist/`, installer binaries).
