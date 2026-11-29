use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tokio::sync::mpsc::UnboundedSender;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

use crate::platform::PlatformCommand;

static RUST_TRAY_ICON_PNG: &[u8] = include_bytes!("../../../../assets/icons/64x64.png");

const MENU_OPEN: &str = "tray-open";
const MENU_CAPTURE: &str = "tray-capture";
const MENU_SETTINGS: &str = "tray-settings";
const MENU_QUIT: &str = "tray-quit";

/// Owns the live OS tray icon / GTK loop so closing the main window can stay resident in tray.
pub struct TrayHolder {
  pub available: bool,
  #[cfg(target_os = "linux")]
  stop_flag: Option<Arc<AtomicBool>>,
  #[cfg(target_os = "linux")]
  gtk_thread: Option<std::thread::JoinHandle<()>>,
  #[cfg(not(target_os = "linux"))]
  _tray_icon: Option<tray_icon::TrayIcon>,
}

impl Drop for TrayHolder {
  fn drop(&mut self) {
    #[cfg(target_os = "linux")]
    {
      if let Some(flag) = self.stop_flag.take() {
        flag.store(true, Ordering::SeqCst);
      }
      if let Some(handle) = self.gtk_thread.take() {
        let _ = handle.join();
      }
    }
  }
}

fn load_rust_tray_icon() -> Result<Icon, String> {
  let dyn_img = image::load_from_memory(RUST_TRAY_ICON_PNG)
    .map_err(|e| format!("Failed decoding red tray icon asset: {e}"))?;
  let rgba = dyn_img.to_rgba8();
  let (w, h) = rgba.dimensions();
  Icon::from_rgba(rgba.into_raw(), w, h).map_err(|e| format!("Bad tray RGBA icon: {e}"))
}

fn build_tray_menu() -> Result<Menu, String> {
  let menu = Menu::new();
  let item_open = MenuItem::with_id(MENU_OPEN, "Open shotify (Rust)", true, None);
  let item_capture = MenuItem::with_id(MENU_CAPTURE, "Capture region", true, None);
  let item_settings = MenuItem::with_id(MENU_SETTINGS, "Settings", true, None);
  let sep = PredefinedMenuItem::separator();
  let item_quit = MenuItem::with_id(MENU_QUIT, "Quit", true, None);

  menu
    .append_items(&[&item_open, &item_capture, &item_settings, &sep, &item_quit])
    .map_err(|e| format!("Failed building tray menu: {e}"))?;
  Ok(menu)
}

fn install_tray_event_handlers(tx: UnboundedSender<PlatformCommand>) {
  let menu_tx = tx.clone();
  MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
    let cmd = match event.id().as_ref() {
      MENU_OPEN => Some(PlatformCommand::ShowWindow),
      MENU_CAPTURE => Some(PlatformCommand::CaptureRegion),
      MENU_SETTINGS => Some(PlatformCommand::OpenSettings),
      MENU_QUIT => Some(PlatformCommand::QuitApp),
      _ => None,
    };
    if let Some(cmd) = cmd {
      let _ = menu_tx.send(cmd);
    }
  }));

  TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| match event {
    TrayIconEvent::Click {
      button: MouseButton::Left,
      button_state: MouseButtonState::Up,
      ..
    }
    | TrayIconEvent::DoubleClick {
      button: MouseButton::Left,
      ..
    } => {
      let _ = tx.send(PlatformCommand::ShowWindow);
    }
    _ => {}
  }));
}

/// Initialize the native system tray icon (with red-tinted logo) and bridge menu events to `tx`.
/// When `wait_for_readiness` is `false` (normal visible startup), Linux GTK/AppIndicator setup runs
/// completely asynchronously off the startup path and notifies via `PlatformCommand::TrayAvailabilityChanged`.
pub fn initialize_tray(
  tx: UnboundedSender<PlatformCommand>,
  wait_for_readiness: bool,
) -> TrayHolder {
  let _ = &Arc::new(AtomicBool::new(false));
  let _ = Ordering::SeqCst;

  install_tray_event_handlers(tx.clone());

  #[cfg(target_os = "linux")]
  {
    let stop_flag = Arc::new(AtomicBool::new(false));
    let thread_stop = Arc::clone(&stop_flag);
    let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel::<bool>(1);

    let join = std::thread::Builder::new()
      .name("shotify-tray-gtk".to_string())
      .spawn(move || {
        if gtk::init().is_err() {
          let _ = ready_tx.send(false);
          let _ = tx.send(PlatformCommand::TrayAvailabilityChanged(false));
          return;
        }

        let icon = match load_rust_tray_icon() {
          Ok(i) => i,
          Err(_) => {
            let _ = ready_tx.send(false);
            let _ = tx.send(PlatformCommand::TrayAvailabilityChanged(false));
            return;
          }
        };
        let menu = match build_tray_menu() {
          Ok(m) => m,
          Err(_) => {
            let _ = ready_tx.send(false);
            let _ = tx.send(PlatformCommand::TrayAvailabilityChanged(false));
            return;
          }
        };

        let tray = match TrayIconBuilder::new()
          .with_menu(Box::new(menu))
          .with_icon(icon)
          .build()
        {
          Ok(t) => t,
          Err(err) => {
            tracing::warn!("[tray] system tray host unavailable: {err}");
            let _ = ready_tx.send(false);
            let _ = tx.send(PlatformCommand::TrayAvailabilityChanged(false));
            return;
          }
        };

        let _ = ready_tx.send(true);
        let _ = tx.send(PlatformCommand::TrayAvailabilityChanged(true));
        while !thread_stop.load(Ordering::SeqCst) {
          while gtk::events_pending() {
            gtk::main_iteration_do(false);
          }
          std::thread::sleep(std::time::Duration::from_millis(25));
        }
        drop(tray);
      });

    match join {
      Ok(handle) => {
        if wait_for_readiness {
          let ok = ready_rx
            .recv_timeout(std::time::Duration::from_secs(2))
            .unwrap_or(false);
          if ok {
            TrayHolder {
              available: true,
              stop_flag: Some(stop_flag),
              gtk_thread: Some(handle),
            }
          } else {
            stop_flag.store(true, Ordering::SeqCst);
            TrayHolder {
              available: false,
              stop_flag: None,
              gtk_thread: None,
            }
          }
        } else {
          TrayHolder {
            available: false,
            stop_flag: Some(stop_flag),
            gtk_thread: Some(handle),
          }
        }
      }
      Err(_) => TrayHolder {
        available: false,
        stop_flag: None,
        gtk_thread: None,
      },
    }
  }

  #[cfg(not(target_os = "linux"))]
  {
    let _ = (wait_for_readiness, tx);
    let icon = match load_rust_tray_icon() {
      Ok(i) => i,
      Err(err) => {
        tracing::warn!("[tray] failed loading icon: {err}");
        return TrayHolder {
          available: false,
          _tray_icon: None,
        };
      }
    };
    let menu = match build_tray_menu() {
      Ok(m) => m,
      Err(err) => {
        tracing::warn!("[tray] failed building menu: {err}");
        return TrayHolder {
          available: false,
          _tray_icon: None,
        };
      }
    };
    match TrayIconBuilder::new()
      .with_menu(Box::new(menu))
      .with_tooltip("shotify (Rust Edition)")
      .with_icon(icon)
      .build()
    {
      Ok(tray) => TrayHolder {
        available: true,
        _tray_icon: Some(tray),
      },
      Err(err) => {
        tracing::warn!("[tray] failed building OS tray icon: {err}");
        TrayHolder {
          available: false,
          _tray_icon: None,
        }
      }
    }
  }
}

static TRAY_STARTED: AtomicBool = AtomicBool::new(false);
static TRAY_SLOT: Mutex<Option<TrayHolder>> = Mutex::new(None);

/// Starts the tray controller once, storing it globally until `shutdown_global_tray()`.
pub fn initialize_global_tray(tx: UnboundedSender<PlatformCommand>, wait_for_readiness: bool) -> bool {
  if TRAY_STARTED.swap(true, Ordering::SeqCst) {
    return TRAY_SLOT
      .lock()
      .ok()
      .and_then(|g| g.as_ref().map(|h| h.available))
      .unwrap_or(false);
  }
  let holder = initialize_tray(tx, wait_for_readiness);
  let avail = holder.available;
  if let Ok(mut slot) = TRAY_SLOT.lock() {
    *slot = Some(holder);
  }
  avail
}

/// Ensures the system tray is started asynchronously after window #1 has mapped.
pub fn ensure_tray_initialized_async(tx: UnboundedSender<PlatformCommand>) {
  if !TRAY_STARTED.load(Ordering::Acquire) {
    let _ = initialize_global_tray(tx, false);
  }
}

/// Joins/drops any active global tray holder on clean exit.
pub fn shutdown_global_tray() {
  if let Ok(mut slot) = TRAY_SLOT.lock() {
    drop(slot.take());
  }
}
