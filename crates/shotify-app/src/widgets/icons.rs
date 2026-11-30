use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use iced::widget::image::{FilterMethod, Handle as ImageHandle};
use iced::{Color, Element};
use kurbo::{BezPath, Circle, PathEl, RoundedRect, Shape};
use tiny_skia::{LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

static RUST_APP_LOGO_PNG: &[u8] = include_bytes!("../../../../assets/icons/64x64.png");

/// Crisp 3x-supersampled UI icons rasterized once per `(IconKind, px, rgba)` via `kurbo` + `tiny-skia`,
/// bypassing `usvg`/`fontdb` system font scans AND `iced_tiny_skia::Canvas` `clip_mask` stroke bugs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum IconKind {
  Pen = 0,
  Type = 1,
  ArrowUpRight = 2,
  Square = 3,
  Circle = 4,
  RotateCcw = 5,
  ChevronDown = 6,
  ChevronRight = 7,
  Folder = 8,
  Trash = 9,
  StepOne = 10,
  Settings = 11,
  Upload = 12,
  Undo = 13,
  Redo = 14,
  WindowMinimize = 15,
  WindowMaximize = 16,
  WindowRestore = 17,
  WindowClose = 18,
}

fn push_bezpath(builder: &mut PathBuilder, bez: &BezPath) {
  for el in bez.elements() {
    match *el {
      PathEl::MoveTo(p) => builder.move_to(p.x as f32, p.y as f32),
      PathEl::LineTo(p) => builder.line_to(p.x as f32, p.y as f32),
      PathEl::QuadTo(c, p) => builder.quad_to(c.x as f32, c.y as f32, p.x as f32, p.y as f32),
      PathEl::CurveTo(c1, c2, p) => {
        builder.cubic_to(
          c1.x as f32,
          c1.y as f32,
          c2.x as f32,
          c2.y as f32,
          p.x as f32,
          p.y as f32,
        );
      }
      PathEl::ClosePath => builder.close(),
    }
  }
}

fn push_svg_str(builder: &mut PathBuilder, d: &str) {
  if let Ok(bez) = BezPath::from_svg(d) {
    push_bezpath(builder, &bez);
  }
}

fn build_icon_path(kind: IconKind) -> (Option<tiny_skia::Path>, f32) {
  let mut b = PathBuilder::new();
  let mut stroke_width = 2.0f32;

  match kind {
    IconKind::Pen => {
      push_svg_str(
        &mut b,
        "M12 20h9 M16.376 3.622a1 1 0 0 1 3.002 3.002L7.368 18.635a2 2 0 0 1-.855.506l-2.872.838a.5.5 0 0 1-.62-.62l.838-2.872a2 2 0 0 1 .506-.854z",
      );
    }
    IconKind::Type => {
      push_svg_str(&mut b, "M4 7V4h16v3 M9 20h6 M12 4v16");
    }
    IconKind::ArrowUpRight => {
      push_svg_str(&mut b, "M7 7h10v10 M7 17 17 7");
    }
    IconKind::Square => {
      push_bezpath(&mut b, &RoundedRect::new(3.0, 3.0, 21.0, 21.0, 2.0).to_path(0.1));
    }
    IconKind::Circle => {
      push_bezpath(&mut b, &Circle::new((12.0, 12.0), 10.0).to_path(0.1));
    }
    IconKind::RotateCcw => {
      push_svg_str(
        &mut b,
        "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8 M3 3v5h5",
      );
    }
    IconKind::ChevronDown => {
      push_svg_str(&mut b, "m6 9 6 6 6-6");
    }
    IconKind::ChevronRight => {
      push_svg_str(&mut b, "m9 6 6 6-6 6");
    }
    IconKind::Folder => {
      push_svg_str(
        &mut b,
        "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z",
      );
    }
    IconKind::Trash => {
      push_svg_str(
        &mut b,
        "M3 6h18 M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6 M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2 M10 11v6 M14 11v6",
      );
    }
    IconKind::StepOne => {
      push_bezpath(&mut b, &Circle::new((12.0, 12.0), 9.0).to_path(0.1));
      push_svg_str(&mut b, "M10.5 9.5 12.5 8v8 M10.5 16h4");
    }
    IconKind::Settings => {
      push_bezpath(&mut b, &Circle::new((12.0, 12.0), 3.0).to_path(0.1));
      push_svg_str(
        &mut b,
        "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z",
      );
    }
    IconKind::Upload => {
      push_svg_str(
        &mut b,
        "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4 M17 8 12 3 7 8 M12 3v12",
      );
    }
    IconKind::Undo => {
      push_svg_str(
        &mut b,
        "M9 14 4 9l5-5 M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5a5.5 5.5 0 0 1-5.5 5.5H11",
      );
    }
    IconKind::Redo => {
      push_svg_str(
        &mut b,
        "m15 14 5-5-5-5 M20 9H9.5A5.5 5.5 0 0 0 4 14.5A5.5 5.5 0 0 0 9.5 20H13",
      );
    }
    IconKind::WindowMinimize => {
      stroke_width = 2.2;
      push_svg_str(&mut b, "M5 12h14");
    }
    IconKind::WindowMaximize => {
      push_bezpath(&mut b, &RoundedRect::new(5.0, 5.0, 19.0, 19.0, 1.5).to_path(0.1));
    }
    IconKind::WindowRestore => {
      push_bezpath(&mut b, &RoundedRect::new(4.0, 9.0, 15.0, 20.0, 1.5).to_path(0.1));
      push_svg_str(
        &mut b,
        "M8 9V6.5A1.5 1.5 0 0 1 9.5 5H18a2 2 0 0 1 2 2v8.5a1.5 1.5 0 0 1-1.5 1.5H15",
      );
    }
    IconKind::WindowClose => {
      stroke_width = 2.2;
      push_svg_str(&mut b, "M6 6 18 18 M18 6 6 18");
    }
  }

  (b.finish(), stroke_width)
}

fn color_rgba8(color: Color) -> (u8, u8, u8, u8) {
  (
    (color.r * 255.0).round().clamp(0.0, 255.0) as u8,
    (color.g * 255.0).round().clamp(0.0, 255.0) as u8,
    (color.b * 255.0).round().clamp(0.0, 255.0) as u8,
    (color.a * 255.0).round().clamp(0.0, 255.0) as u8,
  )
}

fn rasterize_icon_rgba(kind: IconKind, px: u32, color: Color) -> Vec<u8> {
  let Some(mut pixmap) = Pixmap::new(px, px) else {
    return vec![0; (px * px * 4) as usize];
  };
  let (r, g, b, a) = color_rgba8(color);
  let (path_opt, stroke_w) = build_icon_path(kind);
  if let Some(path) = path_opt {
    let mut paint = Paint::default();
    paint.set_color_rgba8(r, g, b, a);
    paint.anti_alias = true;

    let stroke = Stroke {
      width: stroke_w,
      line_cap: LineCap::Round,
      line_join: LineJoin::Round,
      ..Default::default()
    };
    let s = (px as f32) / 24.0;
    pixmap.stroke_path(
      &path,
      &paint,
      &stroke,
      Transform::from_scale(s, s),
      None,
    );
  }

  // `tiny_skia::Pixmap` stores premultiplied RGBA; convert back to straight RGBA for Iced.
  let mut rgba = pixmap.take();
  for chunk in rgba.chunks_exact_mut(4) {
    let alpha = chunk[3];
    if alpha > 0 && alpha < 255 {
      let a16 = alpha as u16;
      chunk[0] = (((chunk[0] as u16) * 255 + (a16 / 2)) / a16).min(255) as u8;
      chunk[1] = (((chunk[1] as u16) * 255 + (a16 / 2)) / a16).min(255) as u8;
      chunk[2] = (((chunk[2] as u16) * 255 + (a16 / 2)) / a16).min(255) as u8;
    }
  }
  rgba
}

fn cached_icon_handle(kind: IconKind, size: f32, color: Color) -> ImageHandle {
  static CACHE: OnceLock<Mutex<HashMap<(u8, u32, u32), ImageHandle>>> = OnceLock::new();
  let px = ((size * 3.0).round() as u32).clamp(24, 96);
  let (r, g, b, a) = color_rgba8(color);
  let rgba_key = u32::from_be_bytes([r, g, b, a]);
  let key = (kind as u8, px, rgba_key);

  let map = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
  if let Ok(guard) = map.lock() {
    if let Some(handle) = guard.get(&key) {
      return handle.clone();
    }
  }

  let handle = ImageHandle::from_rgba(px, px, rasterize_icon_rgba(kind, px, color));
  if let Ok(mut guard) = map.lock() {
    guard.insert(key, handle.clone());
  }
  handle
}

/// Crisp vector-sourced UI icon widget rasterized at 3x supersampling via `kurbo` + `tiny-skia`.
pub fn vector_icon<'a, Message: 'a>(
  kind: IconKind,
  size: f32,
  color: Color,
) -> Element<'a, Message> {
  iced::widget::image(cached_icon_handle(kind, size, color))
    .width(size)
    .height(size)
    .filter_method(FilterMethod::Linear)
    .into()
}

// Shadow & OS mockup thumbnails embedded from assets/thumbnails/.
const SHADOW_HUG_BYTES: &[u8] = include_bytes!("../../../../assets/thumbnails/Hugshadowthumb.png");
const SHADOW_HEAVY_BYTES: &[u8] = include_bytes!("../../../../assets/thumbnails/Heavyshadowthumb.png");
const SHADOW_AMBIENT_BYTES: &[u8] = include_bytes!("../../../../assets/thumbnails/Ambientshadowthumb.png");
const SHADOW_CUSTOM_BYTES: &[u8] = include_bytes!("../../../../assets/thumbnails/customshadowthumb.png");

const MOCKUP_MAC_LIGHT_BYTES: &[u8] = include_bytes!("../../../../assets/thumbnails/os-mockup-mac-1-thumb.png");
const MOCKUP_MAC_DARK_BYTES: &[u8] = include_bytes!("../../../../assets/thumbnails/os-mockup-mac-2-thumb.png");
const MOCKUP_WIN_LIGHT_BYTES: &[u8] = include_bytes!("../../../../assets/thumbnails/os-mockup-win-2-thumb.png");
const MOCKUP_WIN_DARK_BYTES: &[u8] = include_bytes!("../../../../assets/thumbnails/os-mockup-win-1-thumb.png");
const MOCKUP_SAFARI_DARK_BYTES: &[u8] = include_bytes!("../../../../assets/thumbnails/os-mockup-safari-1-thumb.png");

fn decode_static_thumb(bytes: &'static [u8]) -> ImageHandle {
  match image::load_from_memory(bytes) {
    Ok(img) => {
      let rgba = img.to_rgba8();
      let (w, h) = rgba.dimensions();
      ImageHandle::from_rgba(w, h, rgba.into_raw())
    }
    Err(_) => ImageHandle::from_rgba(1, 1, vec![44, 44, 44, 255]),
  }
}

pub fn rust_app_logo_handle() -> ImageHandle {
  static CACHE: OnceLock<ImageHandle> = OnceLock::new();
  CACHE.get_or_init(|| decode_static_thumb(RUST_APP_LOGO_PNG)).clone()
}

pub fn shadow_hug_handle() -> ImageHandle {
  static CACHE: OnceLock<ImageHandle> = OnceLock::new();
  CACHE.get_or_init(|| decode_static_thumb(SHADOW_HUG_BYTES)).clone()
}
pub fn shadow_heavy_handle() -> ImageHandle {
  static CACHE: OnceLock<ImageHandle> = OnceLock::new();
  CACHE.get_or_init(|| decode_static_thumb(SHADOW_HEAVY_BYTES)).clone()
}
pub fn shadow_ambient_handle() -> ImageHandle {
  static CACHE: OnceLock<ImageHandle> = OnceLock::new();
  CACHE.get_or_init(|| decode_static_thumb(SHADOW_AMBIENT_BYTES)).clone()
}
pub fn shadow_custom_handle() -> ImageHandle {
  static CACHE: OnceLock<ImageHandle> = OnceLock::new();
  CACHE.get_or_init(|| decode_static_thumb(SHADOW_CUSTOM_BYTES)).clone()
}

pub fn mockup_mac_light_handle() -> ImageHandle {
  static CACHE: OnceLock<ImageHandle> = OnceLock::new();
  CACHE.get_or_init(|| decode_static_thumb(MOCKUP_MAC_LIGHT_BYTES)).clone()
}
pub fn mockup_mac_dark_handle() -> ImageHandle {
  static CACHE: OnceLock<ImageHandle> = OnceLock::new();
  CACHE.get_or_init(|| decode_static_thumb(MOCKUP_MAC_DARK_BYTES)).clone()
}
pub fn mockup_win_light_handle() -> ImageHandle {
  static CACHE: OnceLock<ImageHandle> = OnceLock::new();
  CACHE.get_or_init(|| decode_static_thumb(MOCKUP_WIN_LIGHT_BYTES)).clone()
}
pub fn mockup_win_dark_handle() -> ImageHandle {
  static CACHE: OnceLock<ImageHandle> = OnceLock::new();
  CACHE.get_or_init(|| decode_static_thumb(MOCKUP_WIN_DARK_BYTES)).clone()
}
pub fn mockup_safari_dark_handle() -> ImageHandle {
  static CACHE: OnceLock<ImageHandle> = OnceLock::new();
  CACHE.get_or_init(|| decode_static_thumb(MOCKUP_SAFARI_DARK_BYTES)).clone()
}

/// Rainbow conic gradient swatch icon matching the 14th `+` custom color tile in `WallpaperGrid.jsx`.
pub fn conic_custom_color_handle() -> ImageHandle {
  static CACHE: OnceLock<ImageHandle> = OnceLock::new();
  CACHE
    .get_or_init(|| {
      let size = 48u32;
      let mut rgba = vec![0u8; (size * size * 4) as usize];
      let cx = (size as f32) / 2.0;
      let cy = (size as f32) / 2.0;

      for y in 0..size {
        for x in 0..size {
          let dx = (x as f32) + 0.5 - cx;
          let dy = (y as f32) + 0.5 - cy;
          let ang = (dy.atan2(dx).to_degrees() + 210.0).rem_euclid(360.0);
          let (r, g, b) = hsv_to_rgb(ang, 0.88, 0.96);
          let idx = ((y * size + x) * 4) as usize;
          rgba[idx] = r;
          rgba[idx + 1] = g;
          rgba[idx + 2] = b;
          rgba[idx + 3] = 255;
        }
      }
      ImageHandle::from_rgba(size, size, rgba)
    })
    .clone()
}

/// Decode static UI thumbnails & conic swatch in background at startup so first sidebar draw is instant.
pub fn prewarm_static_handles() {
  let _ = rust_app_logo_handle();
  let _ = shadow_hug_handle();
  let _ = shadow_heavy_handle();
  let _ = shadow_ambient_handle();
  let _ = shadow_custom_handle();
  let _ = mockup_mac_light_handle();
  let _ = mockup_mac_dark_handle();
  let _ = mockup_win_light_handle();
  let _ = mockup_win_dark_handle();
  let _ = mockup_safari_dark_handle();
  let _ = conic_custom_color_handle();
}

pub fn hsv_to_rgb(h_deg: f32, s: f32, v: f32) -> (u8, u8, u8) {
  let h = h_deg.rem_euclid(360.0) / 60.0;
  let c = v * s;
  let x = c * (1.0 - (h % 2.0 - 1.0).abs());
  let m = v - c;
  let (r1, g1, b1) = match h.floor() as i32 {
    0 => (c, x, 0.0),
    1 => (x, c, 0.0),
    2 => (0.0, c, x),
    3 => (0.0, x, c),
    4 => (x, 0.0, c),
    _ => (c, 0.0, x),
  };
  (
    ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn all_icon_kinds_rasterize_non_empty_pixels() {
    let all = [
      IconKind::Pen,
      IconKind::Type,
      IconKind::ArrowUpRight,
      IconKind::Square,
      IconKind::Circle,
      IconKind::RotateCcw,
      IconKind::ChevronDown,
      IconKind::ChevronRight,
      IconKind::Folder,
      IconKind::Trash,
      IconKind::StepOne,
      IconKind::Settings,
      IconKind::Upload,
      IconKind::Undo,
      IconKind::Redo,
      IconKind::WindowMinimize,
      IconKind::WindowMaximize,
      IconKind::WindowRestore,
      IconKind::WindowClose,
    ];
    for kind in all {
      let rgba = rasterize_icon_rgba(kind, 42, Color::WHITE);
      let visible = rgba.chunks_exact(4).filter(|px| px[3] > 0).count();
      assert!(visible > 20, "Icon {kind:?} rendered too few pixels ({visible})");
    }
  }
}
