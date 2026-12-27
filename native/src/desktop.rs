use crate::{settings, DraftWindow};
use serde::{Deserialize, Serialize};
use slint::{
    winit_030::{
        winit::{
            event::WindowEvent,
            raw_window_handle::{HasWindowHandle, RawWindowHandle},
            window::Window,
        },
        EventResult, WinitWindowAccessor,
    },
    ComponentHandle,
};
use std::{
    fs, io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    sync::Arc,
    thread,
};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
use windows_sys::Win32::{
    Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HWND, RECT, WAIT_OBJECT_0},
    System::Threading::{CreateEventW, SetEvent, WaitForSingleObject, INFINITE},
    UI::WindowsAndMessaging::{
        GetWindowPlacement, SetWindowPlacement, SW_SHOWMAXIMIZED, SW_SHOWNORMAL, WINDOWPLACEMENT,
        WPF_RESTORETOMAXIMIZED,
    },
};

// The per-session auto-reset event doubles as a startup lock and a request to
// restore the first instance. Signals sent before the UI starts are retained.
pub fn acquire() -> io::Result<Option<OwnedHandle>> {
    let name = windows_sys::w!("Local\\DraftGapPlus.Native.Activate");
    // SAFETY: the name is NUL-terminated; the successful handle is owned once.
    unsafe {
        let raw = CreateEventW(std::ptr::null(), 0, 0, name);
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        let existing = GetLastError() == ERROR_ALREADY_EXISTS;
        let event = OwnedHandle::from_raw_handle(raw);
        if existing {
            if SetEvent(raw) == 0 {
                return Err(io::Error::last_os_error());
            }
            return Ok(None);
        }
        Ok(Some(event))
    }
}

fn restore(app: DraftWindow) {
    app.window().with_winit_window(|window| {
        window.set_visible(true);
        window.set_minimized(false);
        window.focus_window();
    });
}

fn tray(app: &DraftWindow) -> Option<TrayIcon> {
    let pixels = image::load_from_memory(include_bytes!(
        "../../apps/frontend/src-tauri/icons/32x32.png"
    ))
    .ok()?
    .into_rgba8();
    let icon = tray_icon::Icon::from_rgba(pixels.into_raw(), 32, 32).ok()?;
    let show = MenuItem::new("Show DraftGap+", true, None);
    let quit = MenuItem::new("Exit", true, None);
    let menu = Menu::with_items(&[&show, &quit]).ok()?;
    let tray = TrayIconBuilder::new()
        .with_tooltip("DraftGap+")
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()
        .ok()?;
    let weak = app.as_weak();
    TrayIconEvent::set_event_handler(Some(move |event| {
        if matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
        ) {
            let _ = weak.upgrade_in_event_loop(restore);
        }
    }));
    let weak = app.as_weak();
    let show_id = show.id().clone();
    let quit_id = quit.id().clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        if event.id == show_id {
            let _ = weak.upgrade_in_event_loop(restore);
        } else if event.id == quit_id {
            let _ = slint::quit_event_loop();
        }
    })));
    Some(tray)
}

#[derive(Serialize, Deserialize)]
struct Placement {
    bounds: [i32; 4],
    maximized: bool,
}

fn handle(window: &Window) -> Option<HWND> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as HWND),
        _ => None,
    }
}

impl Placement {
    fn capture(window: &Window) -> Option<Self> {
        let hwnd = handle(window)?;
        let mut state = WINDOWPLACEMENT {
            length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        // SAFETY: the borrowed window is alive and the output buffer is sized.
        if unsafe { GetWindowPlacement(hwnd, &mut state) } == 0 {
            return None;
        }
        let RECT {
            left,
            top,
            right,
            bottom,
        } = state.rcNormalPosition;
        Some(Self {
            bounds: [left, top, right, bottom],
            maximized: state.showCmd == SW_SHOWMAXIMIZED as u32
                || state.flags & WPF_RESTORETOMAXIMIZED != 0,
        })
    }

    fn apply(&self, window: &Window) {
        let Some(hwnd) = handle(window) else { return };
        let [left, top, right, bottom] = self.bounds;
        if right <= left || bottom <= top {
            return;
        }
        // Windows adjusts workspace coordinates if the old display is gone.
        let state = WINDOWPLACEMENT {
            length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
            showCmd: if self.maximized {
                SW_SHOWMAXIMIZED
            } else {
                SW_SHOWNORMAL
            } as u32,
            rcNormalPosition: RECT {
                left,
                top,
                right,
                bottom,
            },
            ..Default::default()
        };
        // SAFETY: the HWND belongs to this live window and state is initialized.
        unsafe {
            SetWindowPlacement(hwnd, &state);
        }
    }
}

pub fn run(app: &DraftWindow, event: OwnedHandle) -> Result<(), slint::PlatformError> {
    let weak = app.as_weak();
    thread::spawn(move || {
        // SAFETY: the worker owns the event for the lifetime of each wait.
        while unsafe { WaitForSingleObject(event.as_raw_handle(), INFINITE) } == WAIT_OBJECT_0 {
            if weak.upgrade_in_event_loop(restore).is_err() {
                break;
            }
        }
    });
    let path = settings::path().map(|p| p.with_file_name("window.json"));
    let mut load_path = path.clone();
    let tray = tray(app);
    let weak = app.as_weak();
    app.window().on_winit_window_event(move |window, event| {
        match event {
            // Slint sets its preferred dimensions during the first layout.
            WindowEvent::RedrawRequested => {
                if let Some(path) = load_path.take() {
                    let weak = weak.clone();
                    thread::spawn(move || {
                        let Ok(bytes) = fs::read(path) else { return };
                        let Ok(saved) = serde_json::from_slice::<Placement>(&bytes) else {
                            return;
                        };
                        let _ = weak.upgrade_in_event_loop(move |app| {
                            app.window().with_winit_window(|native| saved.apply(native));
                        });
                    });
                }
            }
            WindowEvent::Resized(_) if tray.is_some() => {
                window.with_winit_window(|native| {
                    if native.is_minimized() == Some(true) {
                        native.set_visible(false);
                    }
                });
            }
            _ => {}
        }
        EventResult::Propagate
    });
    // Keep the native window alive until its normal (not minimized) bounds are saved.
    app.window().on_close_requested(|| {
        let _ = slint::quit_event_loop();
        slint::CloseRequestResponse::KeepWindowShown
    });
    app.show()?;
    slint::run_event_loop()?;
    let saved = app.window().with_winit_window(Placement::capture).flatten();
    app.hide()?;
    if let (Some(path), Some(saved)) = (path, saved) {
        if let Ok(bytes) = serde_json::to_vec(&saved) {
            if let Some(dir) = path.parent() {
                let _ = fs::create_dir_all(dir);
            }
            let _ = fs::write(path, bytes);
        }
    }
    Ok(())
}
