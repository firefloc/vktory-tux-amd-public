//! Raw mouse input for VKtory's existing stand-in pad. Based on Whiplash AMD's
//! PC controls (#124), adapted from Makita Launcher a5829c6 (GPL-3.0-or-later).

use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::Instant;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_F1, VK_LBUTTON, VK_RBUTTON,
};
use windows_sys::Win32::UI::Input::{
    GetRawInputData, HRAWINPUT, MOUSE_MOVE_ABSOLUTE, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RAWMOUSE, RID_INPUT, RIDEV_REMOVE, RIM_TYPEMOUSE, RegisterRawInputDevices,
};
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

use super::{PadState, lock, mouse_pad};

#[derive(Default)]
struct Mouse {
    window: usize,
    motion: [i32; 2],
    last_poll: Option<Instant>,
    held_on_capture: u8,
    paused: bool,
}

static MOUSE: LazyLock<Mutex<Mouse>> = LazyLock::new(Mutex::default);

/// `VICTORY_PC_CONTROLS=1` opts into capturing the desktop pointer for the
/// stand-in pad in the default single-pad mode. With `VICTORY_ONE_PAD=0`,
/// capture stays off and a warning is logged once. Keep the opt-in while
/// automatic capture is user-selectable.
fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        if !std::env::var_os("VICTORY_PC_CONTROLS").is_some_and(|value| value == "1") {
            return false;
        }
        if !super::one_pad() {
            tracing::warn!("VICTORY_PC_CONTROLS=1 ignored: mouse capture needs single-pad mode, but VICTORY_ONE_PAD=0 is set");
            return false;
        }
        true
    })
}

fn buttons() -> u8 {
    // SAFETY: queries the left and right physical mouse buttons.
    unsafe {
        u8::from(GetAsyncKeyState(i32::from(VK_LBUTTON)) < 0)
            | (u8::from(GetAsyncKeyState(i32::from(VK_RBUTTON)) < 0) << 1)
    }
}

pub(super) fn take() -> PadState {
    if !enabled() {
        return PadState::default();
    }
    let mut mouse = lock(&MOUSE);
    let [dx, dy] = std::mem::take(&mut mouse.motion);
    // SAFETY: a plain window query. Ignore events as soon as focus changes,
    // even if the corresponding window message has not been processed yet.
    if mouse.window == 0 || unsafe { wm::GetForegroundWindow() } as usize != mouse.window {
        return PadState::default();
    }
    let pressed = buttons();
    mouse.held_on_capture &= pressed;
    let elapsed = mouse
        .last_poll
        .replace(Instant::now())
        .map_or(super::POLL, |at| at.elapsed());
    mouse_pad(dx, dy, elapsed, pressed & !mouse.held_on_capture)
}

pub(in crate::modules) fn message(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<LRESULT> {
    if !enabled() {
        return None;
    }
    match message {
        wm::WM_SETFOCUS => focus(hwnd),
        wm::WM_ACTIVATE if wparam & 0xffff != wm::WA_INACTIVE as usize => focus(hwnd),
        wm::WM_KILLFOCUS | wm::WM_CANCELMODE | wm::WM_NCDESTROY | wm::WM_ACTIVATE => release(hwnd),
        wm::WM_WINDOWPOSCHANGED if owns(hwnd) && !clip(hwnd) => release(hwnd),
        wm::WM_KEYDOWN if wparam == usize::from(VK_F1) && foreground_root(hwnd) => {
            if lparam & (1 << 30) == 0 {
                let pause = owns(hwnd);
                lock(&MOUSE).paused = pause;
                if pause {
                    release(hwnd);
                } else {
                    focus(hwnd);
                }
            }
            return Some(0);
        }
        wm::WM_SETCURSOR if lparam & 0xffff == wm::HTCLIENT as isize && owns(hwnd) => {
            // SAFETY: null hides the cursor over the captured client area.
            unsafe { wm::SetCursor(std::ptr::null_mut()) };
            return Some(1);
        }
        wm::WM_INPUT if owns(hwnd) => {
            raw(hwnd, lparam as HRAWINPUT);
            // SAFETY: the default procedure owns foreground raw-input cleanup.
            return Some(unsafe { wm::DefWindowProcW(hwnd, message, wparam, lparam) });
        }
        _ => {}
    }
    None
}

fn owns(hwnd: HWND) -> bool {
    !hwnd.is_null() && lock(&MOUSE).window == hwnd as usize
}

fn foreground_root(hwnd: HWND) -> bool {
    // SAFETY: these calls only query the window.
    unsafe { wm::GetForegroundWindow() == hwnd && wm::GetAncestor(hwnd, wm::GA_ROOT) == hwnd }
}

pub(in crate::modules) fn focus(hwnd: HWND) {
    if !enabled() || !foreground_root(hwnd) || owns(hwnd) || lock(&MOUSE).paused {
        return;
    }
    let device = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 2,
        dwFlags: 0,
        hwndTarget: hwnd,
    };
    // SAFETY: one mouse registration, for foreground events only.
    if unsafe { RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32) } == 0 {
        tracing::warn!("raw mouse registration failed; keyboard controls remain available");
        return;
    }
    if !clip(hwnd) {
        unregister();
        tracing::warn!("could not capture the cursor; keyboard controls remain available");
        return;
    }
    let mut mouse = lock(&MOUSE);
    if mouse.paused || !foreground_root(hwnd) {
        drop(mouse);
        unregister();
        unclip(hwnd);
        return;
    }
    mouse.window = hwnd as usize;
    mouse.motion = [0; 2];
    mouse.last_poll = None;
    mouse.held_on_capture = buttons();
    drop(mouse);
    // SAFETY: hide the cursor immediately when the window takes it.
    unsafe { wm::SetCursor(std::ptr::null_mut()) };
}

fn clip(hwnd: HWND) -> bool {
    let mut rect = RECT::default();
    // SAFETY: local outputs and a window owned by the caller's process.
    unsafe {
        if wm::GetClientRect(hwnd, &mut rect) == 0 || rect.right <= 0 || rect.bottom <= 0 {
            return false;
        }
        let mut top_left = POINT::default();
        let mut bottom_right = POINT {
            x: rect.right,
            y: rect.bottom,
        };
        ClientToScreen(hwnd, &mut top_left) != 0
            && ClientToScreen(hwnd, &mut bottom_right) != 0
            && wm::ClipCursor(&RECT {
                left: top_left.x,
                top: top_left.y,
                right: bottom_right.x,
                bottom: bottom_right.y,
            }) != 0
    }
}

fn release(hwnd: HWND) {
    let mut mouse = lock(&MOUSE);
    if mouse.window != hwnd as usize || hwnd.is_null() {
        return;
    }
    *mouse = Mouse {
        paused: mouse.paused,
        ..Mouse::default()
    };
    drop(mouse);
    unregister();
    unclip(hwnd);
}

fn unregister() {
    let device = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 2,
        dwFlags: RIDEV_REMOVE,
        hwndTarget: std::ptr::null_mut(),
    };
    // SAFETY: removing a raw-input registration takes a null window.
    if unsafe { RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32) } == 0 {
        tracing::warn!("could not unregister foreground raw mouse input");
    }
}

fn unclip(hwnd: HWND) {
    // SAFETY: a null rectangle releases clipping. Restore the cursor only
    // if this window still has focus, so Alt-Tab leaves the next app alone.
    unsafe {
        wm::ClipCursor(std::ptr::null());
        if wm::GetForegroundWindow() == hwnd {
            wm::SetCursor(wm::LoadCursorW(std::ptr::null_mut(), wm::IDC_ARROW));
        }
    }
}

pub(in crate::modules) fn stop() {
    if enabled() {
        let mut mouse = lock(&MOUSE);
        mouse.paused = true;
        let hwnd = mouse.window as HWND;
        drop(mouse);
        release(hwnd);
    }
}

fn raw(hwnd: HWND, handle: HRAWINPUT) {
    // Fixed-size stack storage is enough for one mouse packet.
    let mut input = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    // SAFETY: RAWINPUT is aligned and the buffer holds `size` bytes.
    let read = unsafe {
        GetRawInputData(
            handle,
            RID_INPUT,
            (&raw mut input).cast(),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    let mouse_bytes = (std::mem::offset_of!(RAWINPUT, data) + size_of::<RAWMOUSE>()) as u32;
    if read == u32::MAX || read < mouse_bytes || input.header.dwType != RIM_TYPEMOUSE {
        return;
    }
    // SAFETY: the returned packet was checked to contain mouse data.
    let event = unsafe { input.data.mouse };
    if event.usFlags & MOUSE_MOVE_ABSOLUTE == 0 {
        let mut mouse = lock(&MOUSE);
        if mouse.window == hwnd as usize {
            mouse.motion[0] = mouse.motion[0].saturating_add(event.lLastX);
            mouse.motion[1] = mouse.motion[1].saturating_add(event.lLastY);
        }
    }
}
