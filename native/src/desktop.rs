use crate::{settings, DraftWindow};
use draftgap_native::league::Event;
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

#[derive(Debug, PartialEq)]
enum GameAction {
    Minimize,
    Restore,
}

fn game_action(
    previous: Option<&Event>,
    event: &Event,
    enabled: bool,
    owned: bool,
    minimized: bool,
) -> Option<GameAction> {
    match event {
        // Opening the app during an existing match is an explicit request to see it.
        Event::InGame
            if enabled
                && !minimized
                && matches!(
                    previous,
                    Some(Event::Lobby | Event::Draft { .. } | Event::Offline)
                ) =>
        {
            Some(GameAction::Minimize)
        }
        Event::Lobby | Event::Draft { .. } if enabled && owned && minimized => {
            Some(GameAction::Restore)
        }
        _ => None,
    }
}

pub fn sync_game(app: &DraftWindow, previous: Option<&Event>, event: &Event) {
    if !app.get_windows_desktop() || (!matches!(event, Event::InGame) && !app.get_game_minimized())
    {
        return;
    }
    let minimized = app
        .window()
        .with_winit_window(|w| w.is_minimized())
        .flatten();
    let Some(minimized) = minimized else { return };
    match game_action(
        previous,
        event,
        app.get_auto_minimize(),
        app.get_game_minimized(),
        minimized,
    ) {
        Some(GameAction::Minimize) => {
            app.set_game_minimized(true);
            app.window().set_minimized(true);
        }
        Some(GameAction::Restore) => restore(app.clone_strong()),
        None => {}
    }
}

#[test]
fn match_window_respects_user_actions() {
    use Event::{InGame, Lobby, Offline};
    let start =
        |previous, enabled, minimized| game_action(previous, &InGame, enabled, false, minimized);
    assert_eq!(start(Some(&Lobby), true, false), Some(GameAction::Minimize));
    assert_eq!(start(None, true, false), None);
    assert_eq!(start(Some(&Lobby), false, false), None);
    assert_eq!(start(Some(&Lobby), true, true), None);
    assert_eq!(game_action(Some(&InGame), &Offline, true, true, true), None);
    assert_eq!(
        game_action(Some(&Offline), &Lobby, true, true, true),
        Some(GameAction::Restore)
    );
    assert_eq!(game_action(Some(&InGame), &Lobby, true, false, true), None);
    assert_eq!(game_action(Some(&InGame), &Lobby, true, true, false), None);
    assert_eq!(game_action(Some(&InGame), &Lobby, false, true, true), None);
}

fn restore(app: DraftWindow) {
    app.set_game_minimized(false);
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

fn startup(enabled: Option<bool>) -> Result<bool, Box<dyn std::error::Error>> {
    use windows_registry::CURRENT_USER;
    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const NAME: &str = "DraftGapPlusNative";
    let exe = std::env::current_exe()?;
    let command = format!("\"{}\"", exe.to_str().ok_or("Invalid executable path")?);
    match enabled {
        Some(true) => CURRENT_USER.create(RUN)?.set_string(NAME, &command)?,
        Some(false) => CURRENT_USER
            .options()
            .write()
            .open(RUN)?
            .remove_value(NAME)?,
        None => {
            return match CURRENT_USER.open(RUN).and_then(|key| key.get_string(NAME)) {
                Ok(value) => Ok(value == command),
                // A missing Run key or native entry is normal before opting in.
                Err(error) if error.code().0 as u32 == 0x80070002 => Ok(false),
                Err(error) => Err(error.into()),
            };
        }
    }
    Ok(enabled == Some(true))
}

fn update_startup(app: &DraftWindow, enabled: Option<bool>) {
    app.set_startup_busy(true);
    let weak = app.as_weak();
    thread::spawn(move || {
        let result = startup(enabled).ok();
        let _ = weak.upgrade_in_event_loop(move |app| {
            app.set_startup_busy(false);
            if let Some(enabled) = result {
                app.set_startup_enabled(enabled);
                app.set_startup_error(Default::default());
            } else {
                app.set_startup_error("Could not access Windows startup settings.".into());
                if let Ok(actual) = startup(None) {
                    app.set_startup_enabled(actual);
                }
            }
        });
    });
}

pub fn run(app: &DraftWindow, event: OwnedHandle) -> Result<(), slint::PlatformError> {
    app.set_windows_desktop(true);
    update_startup(app, None);
    let weak = app.as_weak();
    app.on_set_startup(move |enabled| {
        if let Some(app) = weak.upgrade() {
            update_startup(&app, Some(enabled));
        }
    });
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
            WindowEvent::Resized(_) => {
                window.with_winit_window(|native| {
                    if native.is_minimized() == Some(true) {
                        if tray.is_some() {
                            native.set_visible(false);
                        }
                    } else if let Some(app) = weak.upgrade() {
                        // A manual restore followed by another minimize belongs to the user.
                        app.set_game_minimized(false);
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
