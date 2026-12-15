//! Windows window framing for the shared egui title bar.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::null_mut;
use std::rc::Rc;

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect,
    ScreenToClient,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetCapture, ReleaseCapture, SetCapture, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT,
    TrackMouseEvent,
};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::title_bar::TitleBarHitRects;

const SUBCLASS_ID: usize = 1;
const ALT_KEY_CONTEXT: LPARAM = 1 << 29;

thread_local! {
    // comctl32 subclasses call back on the HWND's own thread. The map owns a
    // reference until detach or WM_NCDESTROY. The callback clones it before
    // calling Win32 so nested messages can safely detach the frame.
    static FRAMES: RefCell<HashMap<HWND, Rc<FrameState>>> = RefCell::default();
}

/// Replaces the visible Win32 caption while preserving the window's native style.
///
/// Store this guard on the native window's thread for as long as it uses
/// [`crate::WizTitleBar`].
pub struct WindowFrame(Rc<FrameState>);

impl WindowFrame {
    /// Install on an existing, decorated Win32 window from its owning thread.
    /// On failure the window can continue to use its original caption.
    pub fn install(window: &impl HasWindowHandle, ctx: &egui::Context) -> Option<Self> {
        let RawWindowHandle::Win32(handle) = window.window_handle().ok()?.as_raw() else {
            return None;
        };
        let hwnd = handle.hwnd.get() as HWND;
        // SAFETY: the borrowed handle is live and these calls do not retain it.
        if unsafe { GetWindowThreadProcessId(hwnd, null_mut()) != GetCurrentThreadId() }
            || window_style(hwnd) & (WS_CAPTION | WS_SYSMENU) != WS_CAPTION | WS_SYSMENU
        {
            return None;
        }

        let state = Rc::new(FrameState {
            hwnd: Cell::new(hwnd),
            regions: Cell::new(HitRegions::default()),
            hovered: Cell::new(None),
            pressed: Cell::new(None),
            ctx: ctx.clone(),
        });
        let inserted = FRAMES
            .try_with(|frames| {
                let mut frames = frames.borrow_mut();
                let Entry::Vacant(slot) = frames.entry(hwnd) else {
                    return false;
                };
                slot.insert(state.clone());
                true
            })
            .ok()?;
        if !inserted {
            return None;
        }

        // SAFETY: the HWND belongs to this thread and the callback looks up
        // Rust state by HWND. No Rust pointer is passed to comctl32.
        if unsafe { SetWindowSubclass(hwnd, Some(subclass), SUBCLASS_ID, 0) } == 0 {
            state.forget_window();
            return None;
        }
        let frame = Self(state);
        refresh_frame(hwnd).then_some(frame)
    }

    /// Update the title bar's viewport-relative egui rectangles after layout.
    pub fn update(&self, hit_rects: TitleBarHitRects, pixels_per_point: f32) {
        let regions = HitRegions {
            rects: hit_rects,
            pixels_per_point,
        };
        if self.0.regions.replace(regions) == regions || self.0.hovered.get().is_none() {
            return;
        }

        // Invalidate hover if the button moved away from a stationary pointer.
        // SAFETY: GetCursorPos writes a POINT to valid memory.
        let mut point = POINT::default();
        let hwnd = self.0.hwnd.get();
        if unsafe { GetCursorPos(&mut point) } == 0
            || button_at_screen(&self.0, hwnd, point) != self.0.hovered.get()
        {
            self.0.set_hovered(None);
        }
    }

    pub fn minimize_hovered(&self) -> bool {
        self.0.hovered.get() == Some(CaptionButton::Minimize)
    }

    pub fn maximize_hovered(&self) -> bool {
        self.0.hovered.get() == Some(CaptionButton::Maximize)
    }

    pub fn close_hovered(&self) -> bool {
        self.0.hovered.get() == Some(CaptionButton::Close)
    }
}

impl Drop for WindowFrame {
    fn drop(&mut self) {
        let hwnd = self.0.forget_window();
        if !hwnd.is_null() {
            // SAFETY: this guard is confined to the HWND thread. WM_NCDESTROY
            // clears its HWND, so a destroyed or reused handle is never used.
            unsafe {
                RemoveWindowSubclass(hwnd, Some(subclass), SUBCLASS_ID);
                if self.0.pressed.take().is_some() && GetCapture() == hwnd {
                    ReleaseCapture();
                }
            }
            refresh_frame(hwnd);
        }
    }
}

struct FrameState {
    hwnd: Cell<HWND>,
    regions: Cell<HitRegions>,
    hovered: Cell<Option<CaptionButton>>,
    pressed: Cell<Option<CaptionButton>>,
    ctx: egui::Context,
}

impl FrameState {
    fn forget_window(&self) -> HWND {
        let hwnd = self.hwnd.replace(null_mut());
        let _ = FRAMES.try_with(|frames| frames.borrow_mut().remove(&hwnd));
        self.hovered.set(None);
        hwnd
    }

    fn set_hovered(&self, button: Option<CaptionButton>) {
        if self.hovered.replace(button) != button {
            self.ctx.request_repaint();
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
struct HitRegions {
    rects: TitleBarHitRects,
    pixels_per_point: f32,
}

impl HitRegions {
    fn contains(self, rect: Option<egui::Rect>, point: POINT) -> bool {
        if !self.pixels_per_point.is_finite() || self.pixels_per_point <= 0.0 {
            return false;
        }
        let x = point.x as f32 / self.pixels_per_point;
        let y = point.y as f32 / self.pixels_per_point;
        // Half-open bounds ensure at most one adjacent button owns a pixel.
        rect.is_some_and(|rect| {
            x >= rect.min.x && x < rect.max.x && y >= rect.min.y && y < rect.max.y
        })
    }

    fn button_at(self, point: POINT, style: u32) -> Option<CaptionButton> {
        [
            (WS_SYSMENU, self.rects.close, CaptionButton::Close),
            (WS_MAXIMIZEBOX, self.rects.maximize, CaptionButton::Maximize),
            (WS_MINIMIZEBOX, self.rects.minimize, CaptionButton::Minimize),
        ]
        .into_iter()
        .find_map(|(flag, rect, button)| {
            (style & flag != 0 && self.contains(rect, point)).then_some(button)
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum CaptionButton {
    Minimize,
    Maximize,
    Close,
}

impl CaptionButton {
    fn hit(self) -> u32 {
        match self {
            Self::Minimize => HTMINBUTTON,
            Self::Maximize => HTMAXBUTTON,
            Self::Close => HTCLOSE,
        }
    }

    fn from_hit(hit: u32) -> Option<Self> {
        match hit {
            HTMINBUTTON => Some(Self::Minimize),
            HTMAXBUTTON => Some(Self::Maximize),
            HTCLOSE => Some(Self::Close),
            _ => None,
        }
    }

    fn command(self, hwnd: HWND) -> u32 {
        match self {
            Self::Minimize => SC_MINIMIZE,
            Self::Maximize if window_style(hwnd) & WS_MAXIMIZE != 0 => SC_RESTORE,
            Self::Maximize => SC_MAXIMIZE,
            Self::Close => SC_CLOSE,
        }
    }
}

unsafe extern "system" fn subclass(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let state = FRAMES
            .try_with(|frames| frames.borrow().get(&hwnd).cloned())
            .ok()
            .flatten()?;
        // SAFETY: parameters are from the window thread's subclass dispatcher.
        unsafe { handle_message(&state, hwnd, message, wparam, lparam) }
    }));
    match result {
        Ok(Some(handled)) => handled,
        // SAFETY: this callback was invoked by the comctl32 subclass chain.
        _ => unsafe { DefSubclassProc(hwnd, message, wparam, lparam) },
    }
}

unsafe fn handle_message(
    state: &FrameState,
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<LRESULT> {
    match message {
        WM_NCDESTROY => {
            state.forget_window();
            // SAFETY: detach from the dying window before forwarding the message.
            unsafe { RemoveWindowSubclass(hwnd, Some(subclass), SUBCLASS_ID) };
        }
        WM_NCCALCSIZE if lparam != 0 && window_style(hwnd) & WS_CAPTION == WS_CAPTION => {
            // SAFETY: LPARAM points to a RECT or NCCALCSIZE_PARAMS depending on
            // WPARAM. The first field of NCCALCSIZE_PARAMS is its output RECT.
            let proposed = unsafe { &mut *(lparam as *mut RECT) };
            if window_style(hwnd) & WS_MAXIMIZE != 0 {
                limit_to_work_area(proposed);
            }
            // The client surface covers the caption, including the top edge.
            // Keeping the window styles lets the OS handle the system menu,
            // window animations and maximization.
            return Some(0);
        }
        WM_NCHITTEST if window_style(hwnd) & WS_CAPTION == WS_CAPTION => {
            return hit_test(state, hwnd, message_point(lparam)).map(|hit| hit as LRESULT);
        }
        WM_SYSKEYDOWN | WM_SYSCHAR
            if wparam == WPARAM::from(b' ')
                && lparam & ALT_KEY_CONTEXT != 0
                && window_style(hwnd) & WS_SYSMENU != 0 =>
        {
            // winit handles WM_SYSCHAR as application text. Let Win32 own
            // both messages of Alt+Space so it can open its system menu.
            // SAFETY: this is a system key message for our live HWND.
            return Some(unsafe { DefWindowProcW(hwnd, message, wparam, lparam) });
        }
        WM_NCMOUSEMOVE => {
            let hovered = CaptionButton::from_hit(wparam as u32);
            if hovered.is_some() && state.hovered.get() != hovered {
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE | TME_NONCLIENT,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                // SAFETY: track is a valid structure for this live HWND.
                unsafe { TrackMouseEvent(&mut track) };
            }
            state.set_hovered(hovered);
            // Forward non-client mouse movement for Windows 11 Snap Layouts.
        }
        WM_NCMOUSELEAVE => state.set_hovered(None),
        WM_NCLBUTTONDOWN => {
            if let Some(button) = CaptionButton::from_hit(wparam as u32) {
                state.pressed.set(Some(button));
                // SAFETY: capture is requested by the owning window thread.
                unsafe { SetCapture(hwnd) };
                return Some(0);
            }
        }
        WM_NCLBUTTONDBLCLK if CaptionButton::from_hit(wparam as u32).is_some() => return Some(0),
        WM_MOUSEMOVE => {
            if let Some(pressed) = state.pressed.get() {
                let hovered = to_screen(hwnd, message_point(lparam))
                    .and_then(|point| button_at_screen(state, hwnd, point));
                state.set_hovered(hovered.filter(|hovered| *hovered == pressed));
                return Some(0);
            }
            state.set_hovered(None);
        }
        WM_LBUTTONUP | WM_NCLBUTTONUP => {
            if let Some(pressed) = state.pressed.take() {
                let point = message_point(lparam);
                let screen = if message == WM_LBUTTONUP {
                    to_screen(hwnd, point)
                } else {
                    Some(point)
                };
                let hovered = screen.and_then(|point| button_at_screen(state, hwnd, point));
                // SAFETY: release this window's capture before posting a native
                // command, which is dispatched via winit's normal window proc.
                unsafe {
                    if GetCapture() == hwnd {
                        ReleaseCapture();
                    }
                    if state.hwnd.get() == hwnd && hovered == Some(pressed) {
                        PostMessageW(hwnd, WM_SYSCOMMAND, pressed.command(hwnd) as WPARAM, 0);
                    }
                }
                return Some(0);
            }
            if message == WM_NCLBUTTONUP && CaptionButton::from_hit(wparam as u32).is_some() {
                return Some(0);
            }
        }
        WM_CANCELMODE | WM_CAPTURECHANGED => {
            state.pressed.set(None);
            state.set_hovered(None);
        }
        _ => {}
    }
    None
}

fn refresh_frame(hwnd: HWND) -> bool {
    // SAFETY: called on the window thread while its handle is live.
    unsafe {
        SetWindowPos(
            hwnd,
            null_mut(),
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        ) != 0
    }
}

fn limit_to_work_area(proposed: &mut RECT) {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: the pointers refer to correctly initialized Win32 structures.
    unsafe {
        let monitor = MonitorFromRect(proposed, MONITOR_DEFAULTTONEAREST);
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return;
        }
    }
    let work = info.rcWork;
    let left = proposed.left.max(work.left);
    let top = proposed.top.max(work.top);
    let right = proposed.right.min(work.right);
    let bottom = proposed.bottom.min(work.bottom);
    if left < right && top < bottom {
        *proposed = RECT {
            left,
            top,
            right,
            bottom,
        };
    }
}

fn window_style(hwnd: HWND) -> u32 {
    // SAFETY: callers provide the HWND owned by this thread.
    unsafe { GetWindowLongW(hwnd, GWL_STYLE) as u32 }
}

fn message_point(lparam: LPARAM) -> POINT {
    // WM_NCHITTEST and the mouse messages encode signed 16-bit coordinates.
    POINT {
        x: i32::from(lparam as i16),
        y: i32::from((lparam >> 16) as i16),
    }
}

fn to_client(hwnd: HWND, mut point: POINT) -> Option<POINT> {
    // SAFETY: point refers to a writable POINT.
    (unsafe { ScreenToClient(hwnd, &mut point) } != 0).then_some(point)
}

fn to_screen(hwnd: HWND, mut point: POINT) -> Option<POINT> {
    // SAFETY: point refers to a writable POINT.
    (unsafe { ClientToScreen(hwnd, &mut point) } != 0).then_some(point)
}

fn button_at_screen(state: &FrameState, hwnd: HWND, screen: POINT) -> Option<CaptionButton> {
    hit_test(state, hwnd, screen).and_then(CaptionButton::from_hit)
}

fn hit_test(state: &FrameState, hwnd: HWND, screen: POINT) -> Option<u32> {
    let style = window_style(hwnd);
    if style & (WS_THICKFRAME | WS_MAXIMIZE) == WS_THICKFRAME
        && let Some(border) = resize_border(hwnd, screen)
    {
        return Some(border);
    }

    let client = to_client(hwnd, screen)?;
    let regions = state.regions.get();
    if let Some(button) = regions.button_at(client, style) {
        return Some(button.hit());
    }
    if regions.contains(regions.rects.drag, client) {
        return Some(HTCAPTION);
    }
    Some(HTCLIENT)
}

fn resize_border(hwnd: HWND, point: POINT) -> Option<u32> {
    let mut bounds = RECT::default();
    // SAFETY: calls use a live HWND and a writable RECT.
    let (width, height) = unsafe {
        if GetWindowRect(hwnd, &mut bounds) == 0 {
            return None;
        }
        let dpi = match GetDpiForWindow(hwnd) {
            0 => 96,
            dpi => dpi,
        };
        let padding = GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
        (
            GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi) + padding,
            GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + padding,
        )
    };

    if point.x < bounds.left
        || point.x >= bounds.right
        || point.y < bounds.top
        || point.y >= bounds.bottom
    {
        return None;
    }
    let left = point.x < bounds.left + width;
    let right = point.x >= bounds.right - width;
    let top = point.y < bounds.top + height;
    let bottom = point.y >= bounds.bottom - height;
    match (left, right, top, bottom) {
        (true, _, true, _) => Some(HTTOPLEFT),
        (_, true, true, _) => Some(HTTOPRIGHT),
        (true, _, _, true) => Some(HTBOTTOMLEFT),
        (_, true, _, true) => Some(HTBOTTOMRIGHT),
        (true, _, _, _) => Some(HTLEFT),
        (_, true, _, _) => Some(HTRIGHT),
        (_, _, true, _) => Some(HTTOP),
        (_, _, _, true) => Some(HTBOTTOM),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caption_targets_do_not_overlap_at_fractional_scaling() {
        let rect = |x| {
            Some(egui::Rect::from_min_size(
                egui::pos2(x, 0.0),
                egui::vec2(44.0, 36.0),
            ))
        };
        let regions = HitRegions {
            rects: TitleBarHitRects {
                minimize: rect(0.0),
                maximize: rect(44.0),
                close: rect(88.0),
                drag: None,
            },
            pixels_per_point: 1.25,
        };
        let button = |x, y| {
            regions
                .button_at(POINT { x, y }, WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU)
                .map(CaptionButton::hit)
        };
        assert_eq!(button(54, 22), Some(HTMINBUTTON));
        assert_eq!(button(55, 22), Some(HTMAXBUTTON));
        assert_eq!(button(110, 22), Some(HTCLOSE));
        assert_eq!(button(165, 22), None);
        assert_eq!(button(109, 45), None);
        assert!(
            regions
                .button_at(POINT { x: 55, y: 22 }, WS_SYSMENU)
                .is_none()
        );
    }

    #[test]
    fn secondary_monitor_points_keep_both_signs() {
        let point = message_point(((-121_i32 << 16) | 0xfffc) as LPARAM);
        assert_eq!((point.x, point.y), (-4, -121));
    }
}
