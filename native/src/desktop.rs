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
    Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromRect, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    },
    System::Threading::{CreateEventW, SetEvent, WaitForSingleObject, INFINITE},
    UI::WindowsAndMessaging::{
        GetWindowPlacement, SetWindowPlacement, SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST,
        SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_SHOWMAXIMIZED, SW_SHOWNORMAL, WINDOWPLACEMENT,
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

fn local_pick_action(event: &Event) -> Option<Option<i64>> {
    match event {
        Event::Draft { allies, live, .. }
            if live.local_picking
                && live.local_slot().is_none_or(|slot| allies[slot].is_none()) =>
        {
            Some(live.local_pick_action)
        }
        _ => None,
    }
}

fn pick_turn_started(previous: Option<&Event>, event: &Event) -> bool {
    let Some(current) = local_pick_action(event) else {
        return false;
    };
    let Some(previous) = previous else {
        return false;
    };
    local_pick_action(previous) != Some(current)
}

fn game_action(
    previous: Option<&Event>,
    event: &Event,
    auto_minimize: bool,
    auto_open_on_turn: bool,
    owned: bool,
    minimized: bool,
    focused: bool,
) -> Option<GameAction> {
    match event {
        // Opening the app during an existing match is an explicit request to see it.
        Event::InGame
            if auto_minimize
                && !minimized
                && matches!(
                    previous,
                    Some(Event::Lobby | Event::Draft { .. } | Event::Offline)
                ) =>
        {
            Some(GameAction::Minimize)
        }
        Event::Draft { .. }
            if auto_open_on_turn
                && pick_turn_started(previous, event)
                && (minimized || !focused) =>
        {
            Some(GameAction::Restore)
        }
        Event::Lobby | Event::Draft { .. } if auto_minimize && owned && minimized => {
            Some(GameAction::Restore)
        }
        _ => None,
    }
}

pub fn sync_game(app: &DraftWindow, previous: Option<&Event>, event: &Event) {
    if !app.get_windows_desktop()
        || (!matches!(event, Event::InGame)
            && !app.get_game_minimized()
            && !(app.get_auto_open_on_turn() && pick_turn_started(previous, event)))
    {
        return;
    }
    let state = app
        .window()
        .with_winit_window(|w| (w.is_minimized(), w.has_focus()));
    let Some((Some(minimized), focused)) = state else {
        return;
    };
    match game_action(
        previous,
        event,
        app.get_auto_minimize(),
        app.get_auto_open_on_turn(),
        app.get_game_minimized(),
        minimized,
        focused,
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
    use draftgap_native::league::Live;
    use Event::{Draft, InGame, Lobby, Offline};
    let draft = |local_picking, action_id, locked: bool| Draft {
        allies: [locked.then(|| "103".into()), None, None, None, None],
        enemies: Default::default(),
        hovers: Default::default(),
        assigned: [[None; 5]; 2],
        bans: Vec::new(),
        live: Live {
            cells: [[Some(1), None, None, None, None], [None; 5]],
            local: Some(1),
            local_pick_action: action_id,
            local_picking,
            ..Live::default()
        },
    };
    let start = |previous, enabled, minimized| {
        game_action(previous, &InGame, enabled, true, false, minimized, false)
    };
    assert_eq!(start(Some(&Lobby), true, false), Some(GameAction::Minimize));
    assert_eq!(start(None, true, false), None);
    assert_eq!(start(Some(&Lobby), false, false), None);
    assert_eq!(start(Some(&Lobby), true, true), None);
    assert_eq!(
        game_action(Some(&InGame), &Offline, true, true, true, true, false),
        None
    );
    assert_eq!(
        game_action(Some(&Offline), &Lobby, true, true, true, true, false),
        Some(GameAction::Restore)
    );
    assert_eq!(
        game_action(Some(&InGame), &Lobby, true, true, false, true, false),
        None
    );
    assert_eq!(
        game_action(Some(&InGame), &Lobby, true, true, true, false, false),
        None
    );
    assert_eq!(
        game_action(Some(&InGame), &Lobby, false, true, true, true, false),
        None
    );

    let waiting = draft(false, Some(10), false);
    let my_turn = draft(true, Some(10), false);
    let next_turn = draft(true, Some(20), false);
    let locked = draft(true, Some(10), true);
    assert_eq!(
        game_action(Some(&waiting), &my_turn, false, true, false, true, false),
        Some(GameAction::Restore)
    );
    assert_eq!(
        game_action(Some(&waiting), &my_turn, false, true, false, false, false),
        Some(GameAction::Restore)
    );
    assert_eq!(
        game_action(Some(&Lobby), &my_turn, false, true, false, false, false),
        Some(GameAction::Restore)
    );
    assert_eq!(
        game_action(Some(&waiting), &my_turn, false, true, false, false, true),
        None
    );
    assert_eq!(
        game_action(Some(&waiting), &my_turn, false, false, false, true, false),
        None
    );
    assert_eq!(
        game_action(None, &my_turn, false, true, false, false, false),
        None
    );
    assert_eq!(
        game_action(Some(&my_turn), &my_turn, false, true, false, false, false),
        None
    );
    assert_eq!(
        game_action(Some(&my_turn), &next_turn, false, true, false, false, false),
        Some(GameAction::Restore)
    );
    assert_eq!(
        game_action(Some(&waiting), &locked, false, true, false, true, false),
        None
    );
}

fn raise_to_front(window: &Window) {
    let Some(hwnd) = handle(window) else { return };
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW;
    // SAFETY: the HWND belongs to this live winit window.
    unsafe {
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, flags);
        SetWindowPos(hwnd, HWND_NOTOPMOST, 0, 0, 0, 0, flags);
    }
}

fn restore(app: DraftWindow) {
    app.set_game_minimized(false);
    app.window().with_winit_window(|window| {
        window.set_visible(true);
        if window.is_minimized() == Some(true) {
            window.set_minimized(false);
        }
        raise_to_front(window);
        window.focus_window();
        window.request_redraw();
    });
}

fn tray(app: &DraftWindow) -> Option<TrayIcon> {
    let pixels = image::load_from_memory(include_bytes!("../assets/icons/32x32.png"))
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

    fn valid(&self) -> bool {
        let [left, top, right, bottom] = self.bounds;
        left < right && top < bottom
    }

    fn fit(&mut self, monitor: &MONITORINFO, center: bool) {
        fn axis(start: i32, end: i32, origin: i32, available: i32, center: bool) -> (i32, i32) {
            let size = end.saturating_sub(start).min(available);
            let slack = available - size;
            let start = if center {
                origin + slack / 2
            } else {
                start.clamp(origin, origin + slack)
            };
            (start, start + size)
        }

        // WINDOWPLACEMENT uses workspace coordinates: a top/left taskbar reduces
        // the usable size but doesn't move the monitor's workspace origin.
        let work = monitor.rcWork;
        let [left, top, right, bottom] = self.bounds;
        let (left, right) = axis(
            left,
            right,
            monitor.rcMonitor.left,
            work.right - work.left,
            center,
        );
        let (top, bottom) = axis(
            top,
            bottom,
            monitor.rcMonitor.top,
            work.bottom - work.top,
            center,
        );
        self.bounds = [left, top, right, bottom];
    }

    fn apply(window: &Window, saved: Option<Self>) {
        let Some(hwnd) = handle(window) else { return };
        let saved = saved.filter(Self::valid);
        let center = saved.is_none();
        let Some(mut placement) = saved.or_else(|| Self::capture(window).filter(Self::valid))
        else {
            return;
        };
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: the window is live and both rectangle and output buffer are initialized.
        unsafe {
            let monitor = if center {
                MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)
            } else {
                let [left, top, right, bottom] = placement.bounds;
                MonitorFromRect(
                    &RECT {
                        left,
                        top,
                        right,
                        bottom,
                    },
                    MONITOR_DEFAULTTONEAREST,
                )
            };
            if GetMonitorInfoW(monitor, &mut info) != 0 {
                placement.fit(&info, center);
            }
        }
        let [left, top, right, bottom] = placement.bounds;
        let state = WINDOWPLACEMENT {
            length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
            showCmd: if placement.maximized {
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

#[cfg(test)]
mod placement_tests {
    use super::*;

    fn monitor(left: i32, top: i32) -> MONITORINFO {
        MONITORINFO {
            rcMonitor: RECT {
                left,
                top,
                right: left + 1920,
                bottom: top + 1080,
            },
            rcWork: RECT {
                left,
                top,
                right: left + 1920,
                bottom: top + 1030,
            },
            ..Default::default()
        }
    }

    #[test]
    fn fresh_window_centers_after_layout_at_125_percent() {
        let mut p = Placement {
            bounds: [100, 163, 1625, 1163],
            maximized: false,
        };
        p.fit(&monitor(0, 0), true);
        assert_eq!(p.bounds, [197, 15, 1722, 1015]);
    }

    #[test]
    fn restore_moves_only_overflowing_axis_and_keeps_maximized() {
        let mut p = Placement {
            bounds: [100, 163, 1625, 1163],
            maximized: true,
        };
        p.fit(&monitor(0, 0), false);
        assert_eq!(p.bounds, [100, 30, 1625, 1030]);
        assert!(p.maximized);
    }

    #[test]
    fn negative_workspace_placement_does_not_drift_with_left_taskbar() {
        let mut m = monitor(-1920, -200);
        m.rcWork.left += 60;
        let bounds = [-1910, -180, -400, 800];
        let mut p = Placement {
            bounds,
            maximized: false,
        };
        p.fit(&m, false);
        assert_eq!(p.bounds, bounds);
        p.bounds = [-2500, -500, 100, 900];
        p.fit(&m, false);
        assert_eq!(p.bounds, [-1920, -200, -60, 830]);
    }

    #[test]
    fn disconnected_display_keeps_size_on_nearest_monitor() {
        let mut p = Placement {
            bounds: [2200, 50, 3600, 950],
            maximized: false,
        };
        p.fit(&monitor(0, 0), false);
        assert_eq!(p.bounds, [520, 50, 1920, 950]);
        p.bounds = [0, 50, 0, 950];
        assert!(!p.valid());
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
    let mut load_path = Some(path.clone());
    let tray = tray(app);
    let weak = app.as_weak();
    app.window().on_winit_window_event(move |window, event| {
        match event {
            // Slint sets its preferred dimensions during the first layout.
            WindowEvent::RedrawRequested => {
                if let Some(path) = load_path.take() {
                    let weak = weak.clone();
                    thread::spawn(move || {
                        let saved = path
                            .and_then(|path| fs::read(path).ok())
                            .and_then(|bytes| serde_json::from_slice(&bytes).ok());
                        let _ = weak.upgrade_in_event_loop(move |app| {
                            app.window()
                                .with_winit_window(|native| Placement::apply(native, saved));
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
        // The event loop has stopped; finish the write before process exit.
        let _ = thread::spawn(move || {
            if let Ok(bytes) = serde_json::to_vec(&saved) {
                if let Some(dir) = path.parent() {
                    let _ = fs::create_dir_all(dir);
                }
                let _ = fs::write(path, bytes);
            }
        })
        .join();
    }
    Ok(())
}
