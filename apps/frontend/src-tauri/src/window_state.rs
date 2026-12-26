use serde::{Deserialize, Serialize};
use std::{fs, sync::Mutex};
use tauri::{App, Manager, PhysicalPosition, PhysicalSize, Window, WindowEvent};

// Tauri positions the outer frame but sizes the client area, both in physical pixels.
#[derive(Clone, Copy, Deserialize, Serialize)]
struct WindowState {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    maximized: bool,
}

impl WindowState {
    fn capture(window: &Window) -> Option<Self> {
        let position = window.outer_position().ok()?;
        let size = window.inner_size().ok()?;
        // Tauri 1.2 has no is_minimized(). Windows parks minimized windows here.
        if size.width == 0 || size.height == 0 || (position.x == -32000 && position.y == -32000) {
            return None;
        }
        Some(Self {
            x: position.x,
            y: position.y,
            width: size.width,
            height: size.height,
            maximized: false,
        })
    }

    fn reachable(&self, origin: &PhysicalPosition<i32>, size: &PhysicalSize<u32>) -> bool {
        // Require a draggable strip, not just a corner or the bottom of the window.
        let x = i64::from(self.x) - i64::from(origin.x);
        let y = i64::from(self.y) - i64::from(origin.y);
        let visible = (x + i64::from(self.width)).min(i64::from(size.width)) - x.max(0);
        visible >= i64::from(self.width.min(120)) && y >= 0 && y + 32 <= i64::from(size.height)
    }

    fn fit(&mut self, origin: &PhysicalPosition<i32>, screen: &PhysicalSize<u32>) -> Option<()> {
        // Leave room for decorations and the taskbar on a smaller replacement display.
        self.width = self.width.min(screen.width.checked_sub(48)?);
        self.height = self.height.min(screen.height.checked_sub(96)?);
        self.x = origin.x.checked_add(((screen.width - self.width) / 2) as i32)?;
        self.y = origin.y.checked_add(((screen.height - self.height) / 2) as i32)?;
        Some(())
    }

    fn restore(mut self, window: &Window) -> Option<Self> {
        if self.width < 120 || self.height < 80 {
            return None;
        }
        let monitors = window.available_monitors().ok()?;
        let target = monitors
            .iter()
            .find(|m| self.reachable(m.position(), m.size()));
        let monitor = target
            .cloned()
            .or_else(|| window.primary_monitor().ok().flatten())
            .or_else(|| monitors.first().cloned())?;
        let screen = monitor.size();
        if target.is_none() || self.width > screen.width || self.height > screen.height {
            self.fit(monitor.position(), screen)?;
        }
        window
            .set_position(PhysicalPosition::new(self.x, self.y))
            .ok()?;
        window
            .set_size(PhysicalSize::new(self.width, self.height))
            .ok()?;
        if self.maximized {
            let _ = window.maximize();
        }
        Some(self)
    }
}

pub fn install(app: &App) {
    let (window, dir) = match (app.get_window("main"), app.path_resolver().app_config_dir()) {
        (Some(window), Some(dir)) => (window, dir),
        _ => return,
    };
    let path = dir.join("window-state.json");
    let initial = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<WindowState>(&bytes).ok())
        .and_then(|state| state.restore(&window))
        .or_else(|| WindowState::capture(&window));
    let state = Mutex::new(initial);
    let main = window.clone();
    window.on_window_event(move |event| {
        match event {
            WindowEvent::Moved(_) | WindowEvent::Resized(_) | WindowEvent::CloseRequested { .. } => {}
            _ => return,
        }
        let mut state = match state.lock() {
            Ok(state) => state,
            Err(_) => return,
        };
        if matches!(main.is_fullscreen(), Ok(false)) {
            match main.is_maximized() {
                Ok(true) => {
                    if let Some(normal) = state.as_mut() {
                        normal.maximized = true;
                    }
                }
                Ok(false) => {
                    if let Some(normal) = WindowState::capture(&main) {
                        *state = Some(normal);
                    }
                }
                Err(_) => {}
            }
        }
        if let (WindowEvent::CloseRequested { .. }, Some(saved)) = (event, state.as_ref()) {
            if let Ok(bytes) = serde_json::to_vec(saved) {
                let _ = fs::create_dir_all(&dir).and_then(|_| fs::write(&path, bytes));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAVED: WindowState = WindowState {
        x: -1500,
        y: 40,
        width: 1200,
        height: 800,
        maximized: true,
    };

    #[test]
    fn fits_smaller_replacement_display_without_losing_maximization() {
        let mut state = SAVED;
        let origin = PhysicalPosition::new(0, 0);
        let size = PhysicalSize::new(1024, 768);
        state.fit(&origin, &size).unwrap();
        assert!(state.reachable(&origin, &size));
        assert_eq!((state.x, state.y), (24, 48));
        assert_eq!((state.width, state.height), (976, 672));
        assert!(state.maximized);
    }

    #[test]
    fn title_bar_must_remain_reachable() {
        let mut state = SAVED;
        let primary = PhysicalPosition::new(0, 0);
        let size = PhysicalSize::new(1920, 1080);
        assert!(state.reachable(&PhysicalPosition::new(-1920, 0), &size));
        assert!(!state.reachable(&primary, &size));
        state.x = 1900;
        assert!(!state.reachable(&primary, &size));
        state.x = 100;
        state.y = -500;
        assert!(!state.reachable(&primary, &size));
        state.y = 0;
        assert!(state.reachable(&primary, &size));
    }
}
