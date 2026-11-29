use std::error::Error;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;

use smithay_client_toolkit::compositor::{CompositorState, SurfaceData};
use smithay_client_toolkit::reexports::client::backend::ObjectId;
use smithay_client_toolkit::reexports::client::protocol::wl_subsurface::WlSubsurface;
use smithay_client_toolkit::reexports::client::protocol::wl_surface::WlSurface;
use smithay_client_toolkit::reexports::client::{Dispatch, QueueHandle};
use smithay_client_toolkit::reexports::csd_frame::{
  CursorIcon, DecorationsFrame, FrameAction, FrameClick, WindowManagerCapabilities, WindowState,
};
use smithay_client_toolkit::shell::xdg::fallback_frame::FallbackFrame;
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shm::Shm;
use smithay_client_toolkit::subcompositor::{SubcompositorState, SubsurfaceData};

/// Lightweight replacement for `sctk_adwaita::FrameConfig` avoiding blocking
/// `dbus-send` / `gsettings` / `fc-match` subprocess spawns on startup.
#[derive(Debug, Clone, Copy, Default)]
pub struct FrameConfig;

impl FrameConfig {
  pub fn auto() -> Self {
    Self
  }

  pub fn light() -> Self {
    Self
  }

  pub fn dark() -> Self {
    Self
  }
}

/// Delegates to `smithay_client_toolkit::FallbackFrame` without spawning blocking
/// desktop-portal subprocesses or embedding unused fallback fonts.
#[derive(Debug)]
pub struct AdwaitaFrame<State>(FallbackFrame<State>);

impl<State> AdwaitaFrame<State>
where
  State: Dispatch<WlSurface, SurfaceData> + Dispatch<WlSubsurface, SubsurfaceData> + 'static,
{
  pub fn new(
    base_surface: &impl WaylandSurface,
    shm: &Shm,
    _compositor: Arc<CompositorState>,
    subcompositor: Arc<SubcompositorState>,
    queue_handle: QueueHandle<State>,
    _frame_config: FrameConfig,
  ) -> Result<Self, Box<dyn Error>> {
    Ok(Self(FallbackFrame::new(
      base_surface,
      shm,
      subcompositor,
      queue_handle,
    )?))
  }

  pub fn set_config(&mut self, _config: FrameConfig) {}
}

impl<State> DecorationsFrame for AdwaitaFrame<State>
where
  State: Dispatch<WlSurface, SurfaceData> + Dispatch<WlSubsurface, SubsurfaceData> + 'static,
{
  fn on_click(
    &mut self,
    timestamp: Duration,
    click: FrameClick,
    pressed: bool,
  ) -> Option<FrameAction> {
    self.0.on_click(timestamp, click, pressed)
  }

  fn click_point_moved(
    &mut self,
    timestamp: Duration,
    surface_id: &ObjectId,
    x: f64,
    y: f64,
  ) -> Option<CursorIcon> {
    self.0.click_point_moved(timestamp, surface_id, x, y)
  }

  fn click_point_left(&mut self) {
    self.0.click_point_left();
  }

  fn update_state(&mut self, state: WindowState) {
    self.0.update_state(state);
  }

  fn update_wm_capabilities(&mut self, wm_capabilities: WindowManagerCapabilities) {
    self.0.update_wm_capabilities(wm_capabilities);
  }

  fn resize(&mut self, width: NonZeroU32, height: NonZeroU32) {
    self.0.resize(width, height);
  }

  fn set_scaling_factor(&mut self, scale_factor: f64) {
    self.0.set_scaling_factor(scale_factor);
  }

  fn location(&self) -> (i32, i32) {
    self.0.location()
  }

  fn subtract_borders(
    &self,
    width: NonZeroU32,
    height: NonZeroU32,
  ) -> (Option<NonZeroU32>, Option<NonZeroU32>) {
    self.0.subtract_borders(width, height)
  }

  fn add_borders(&self, width: u32, height: u32) -> (u32, u32) {
    self.0.add_borders(width, height)
  }

  fn is_dirty(&self) -> bool {
    self.0.is_dirty()
  }

  fn set_hidden(&mut self, hidden: bool) {
    self.0.set_hidden(hidden);
  }

  fn is_hidden(&self) -> bool {
    self.0.is_hidden()
  }

  fn set_resizable(&mut self, resizable: bool) {
    self.0.set_resizable(resizable);
  }

  fn draw(&mut self) -> bool {
    self.0.draw()
  }

  fn set_title(&mut self, title: impl Into<String>) {
    self.0.set_title(title);
  }
}
