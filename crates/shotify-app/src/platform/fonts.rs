use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

static USED_FAST_BOOT: AtomicBool = AtomicBool::new(false);
static DEFERRED_LOAD_STARTED: AtomicBool = AtomicBool::new(false);

fn xml_escape(input: &str) -> String {
  input
    .replace('&', "&amp;")
    .replace('<', "&lt;")
    .replace('>', "&gt;")
}

fn cache_root() -> Option<PathBuf> {
  dirs::cache_dir().map(|d| d.join("shotify-rust").join("boot-fonts"))
}

fn symlink_replace(src: &Path, dst: &Path) {
  let _ = std::fs::remove_file(dst);
  #[cfg(unix)]
  let _ = std::os::unix::fs::symlink(src, dst);
  #[cfg(not(unix))]
  let _ = std::fs::copy(src, dst);
}

#[cfg(target_os = "linux")]
fn ensure_initial_fallback_boot_cache(root: &Path) -> bool {
  let conf_path = root.join("boot-fonts.conf");
  let fonts_dir = root.join("fonts");
  if conf_path.is_file()
    && std::fs::read_dir(&fonts_dir)
      .map(|mut d| d.next().is_some())
      .unwrap_or(false)
  {
    return true;
  }

  // First launch before cache exists: probe standard Linux sans/mono paths (zero dir walks).
  let sans_candidates = [
    ("/usr/share/fonts/noto/NotoSans-Regular.ttf", "Noto Sans"),
    (
      "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
      "Noto Sans",
    ),
    (
      "/usr/share/fonts/liberation-sans/LiberationSans-Regular.ttf",
      "Liberation Sans",
    ),
    (
      "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
      "Liberation Sans",
    ),
    (
      "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf",
      "DejaVu Sans",
    ),
    (
      "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
      "DejaVu Sans",
    ),
    ("/usr/share/fonts/TTF/DejaVuSans.ttf", "DejaVu Sans"),
    (
      "/usr/share/fonts/cantarell/Cantarell-Regular.otf",
      "Cantarell",
    ),
  ];
  let Some((sans_path, sans_family)) = sans_candidates
    .iter()
    .find(|(p, _)| Path::new(p).is_file())
    .copied()
  else {
    return false;
  };

  if std::fs::create_dir_all(&fonts_dir).is_err() {
    return false;
  }
  let ext = Path::new(sans_path)
    .extension()
    .and_then(|e| e.to_str())
    .unwrap_or("ttf");
  symlink_replace(Path::new(sans_path), &fonts_dir.join(format!("sans.{ext}")));

  let mut mono_alias = String::new();
  let mono_candidates = [
    (
      "/usr/share/fonts/liberation-mono/LiberationMono-Regular.ttf",
      "Liberation Mono",
    ),
    (
      "/usr/share/fonts/dejavu-sans-mono-fonts/DejaVuSansMono.ttf",
      "DejaVu Sans Mono",
    ),
    (
      "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
      "DejaVu Sans Mono",
    ),
    ("/usr/share/fonts/TTF/DejaVuSansMono.ttf", "DejaVu Sans Mono"),
  ];
  if let Some((mono_path, mono_family)) = mono_candidates
    .iter()
    .find(|(p, _)| Path::new(p).is_file())
    .copied()
  {
    let mext = Path::new(mono_path)
      .extension()
      .and_then(|e| e.to_str())
      .unwrap_or("ttf");
    symlink_replace(
      Path::new(mono_path),
      &fonts_dir.join(format!("mono.{mext}")),
    );
    mono_alias = format!(
      "\n  <alias><family>monospace</family><prefer><family>{}</family></prefer></alias>",
      xml_escape(mono_family)
    );
  }

  let xml = format!(
    "<fontconfig>\n  <dir>{}</dir>\n  <alias><family>sans-serif</family><prefer><family>{}</family></prefer></alias>{}\n</fontconfig>\n",
    xml_escape(&fonts_dir.to_string_lossy()),
    xml_escape(sans_family),
    mono_alias
  );
  std::fs::write(&conf_path, xml).is_ok()
}

/// Initializes Iced/cosmic-text's global `FontSystem` on the main thread before any worker
/// threads are spawned, pointing `FONTCONFIG_FILE` temporarily at a lightweight 2-3 font cache so
/// startup skips synchronous scanning of hundreds of megabytes of font files.
/// Restores `FONTCONFIG_FILE` immediately after `font_system()` is constructed.
pub fn prewarm_boot_fonts_single_threaded() {
  #[cfg(target_os = "linux")]
  {
    if std::env::var_os("FONTCONFIG_FILE").is_some() {
      drop(iced::advanced::graphics::text::font_system().read());
      return;
    }
    if let Some(root) = cache_root() {
      if ensure_initial_fallback_boot_cache(&root) {
        let conf = root.join("boot-fonts.conf");
        // SAFETY: Called once in `main()` before spawning background threads or tokio runtime.
        std::env::set_var("FONTCONFIG_FILE", &conf);
        drop(iced::advanced::graphics::text::font_system().read());
        std::env::remove_var("FONTCONFIG_FILE");
        USED_FAST_BOOT.store(true, Ordering::Release);
        return;
      }
    }
  }
  drop(iced::advanced::graphics::text::font_system().read());
}

#[cfg(target_os = "linux")]
fn run_fc_match(pattern: &str) -> Option<(String, PathBuf)> {
  let out = std::process::Command::new("fc-match")
    .args(["-f", "%{family}\n%{file}\n", pattern])
    .output()
    .ok()?;
  if !out.status.success() {
    return None;
  }
  let stdout = String::from_utf8_lossy(&out.stdout);
  let mut lines = stdout.lines();
  let family = lines.next()?.trim().split(',').next()?.trim().to_string();
  let path = PathBuf::from(lines.next()?.trim());
  if family.is_empty() || !path.is_file() {
    return None;
  }
  Some((family, path))
}

#[cfg(target_os = "linux")]
fn refresh_boot_font_cache() {
  let Some(root) = cache_root() else {
    return;
  };
  let fonts_dir = root.join("fonts");
  if std::fs::create_dir_all(&fonts_dir).is_err() {
    return;
  }
  let Some((sans_family, sans_reg)) = run_fc_match("sans") else {
    return;
  };
  let sans_bold = run_fc_match("sans:bold").map(|(_, p)| p);
  let mono = run_fc_match("monospace");

  if let Ok(entries) = std::fs::read_dir(&fonts_dir) {
    for entry in entries.flatten() {
      let _ = std::fs::remove_file(entry.path());
    }
  }

  let reg_ext = sans_reg.extension().and_then(|e| e.to_str()).unwrap_or("ttf");
  symlink_replace(&sans_reg, &fonts_dir.join(format!("sans-regular.{reg_ext}")));

  if let Some(bold_path) = sans_bold.filter(|p| p != &sans_reg) {
    let ext = bold_path.extension().and_then(|e| e.to_str()).unwrap_or("ttf");
    symlink_replace(&bold_path, &fonts_dir.join(format!("sans-bold.{ext}")));
  }

  let mono_alias = if let Some((mono_family, mono_path)) = mono {
    let ext = mono_path.extension().and_then(|e| e.to_str()).unwrap_or("ttf");
    symlink_replace(&mono_path, &fonts_dir.join(format!("mono-regular.{ext}")));
    format!(
      "\n  <alias><family>monospace</family><prefer><family>{}</family></prefer></alias>",
      xml_escape(&mono_family)
    )
  } else {
    String::new()
  };

  let conf = format!(
    "<fontconfig>\n  <dir>{}</dir>\n  <alias><family>sans-serif</family><prefer><family>{}</family></prefer></alias>{}\n</fontconfig>\n",
    xml_escape(&fonts_dir.to_string_lossy()),
    xml_escape(&sans_family),
    mono_alias
  );
  let _ = std::fs::write(root.join("boot-fonts.conf"), conf);
}

#[cfg(target_os = "linux")]
fn collect_font_files(dir: &Path, out: &mut Vec<PathBuf>) {
  let Ok(entries) = std::fs::read_dir(dir) else {
    return;
  };
  for entry in entries.flatten() {
    let path = entry.path();
    if path.is_dir() {
      collect_font_files(&path, out);
    } else if matches!(
      path.extension().and_then(|e| e.to_str()),
      Some("ttf" | "ttc" | "TTF" | "TTC" | "otf" | "otc" | "OTF" | "OTC")
    ) {
      out.push(path);
    }
  }
}

/// After Window #1 opens, refreshes the boot font cache for next launch and incrementally loads
/// the full system font directories into `font_system()` without blocking the UI thread.
pub fn schedule_deferred_system_font_refresh() {
  #[cfg(target_os = "linux")]
  {
    if DEFERRED_LOAD_STARTED.swap(true, Ordering::AcqRel) {
      return;
    }
    tokio::spawn(async {
      tokio::time::sleep(std::time::Duration::from_millis(160)).await;
      let _ = tokio::task::spawn_blocking(|| {
        refresh_boot_font_cache();
        if !USED_FAST_BOOT.load(Ordering::Acquire) {
          return;
        }
        let mut files = Vec::new();
        for dir in [PathBuf::from("/usr/share/fonts"), PathBuf::from("/usr/local/share/fonts")] {
          collect_font_files(&dir, &mut files);
        }
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
          collect_font_files(&home.join(".fonts"), &mut files);
          collect_font_files(&home.join(".local/share/fonts"), &mut files);
        }
        for chunk in files.chunks(8) {
          if let Ok(mut guard) = iced::advanced::graphics::text::font_system().write() {
            let db = guard.raw().db_mut();
            for path in chunk {
              let _ = db.load_font_file(path);
            }
          }
          std::thread::yield_now();
        }
      })
      .await;
    });
  }
}
