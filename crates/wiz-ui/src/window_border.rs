//! Native Windows outlines for Wiz windows.

use std::ptr::{from_mut, from_ref, null_mut, without_provenance_mut};
use std::sync::atomic::{AtomicUsize, Ordering};

use egui::{Color32, Context};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT, DWMWA_VISIBLE_FRAME_BORDER_THICKNESS,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT, DWMWCP_ROUND, DWMWINDOWATTRIBUTE,
    DwmGetWindowAttribute, DwmSetWindowAttribute,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetPropW, GetWindowLongW, GetWindowThreadProcessId, RemovePropW,
    SPI_GETHIGHCONTRAST, SetPropW, SystemParametersInfoW, WM_NCDESTROY, WS_CAPTION, WS_CHILD,
    WS_THICKFRAME,
};

use crate::Palette;

const SUBCLASS_ID: usize = 1;
const BORDER_PROPERTY: *const u16 = windows_sys::w!("BatchRouter.Wiz.WindowBorder");
static NEXT_TOKEN: AtomicUsize = AtomicUsize::new(1);

/// Color of the Wiz outline for the current palette and activation state.
pub fn border_color(palette: &Palette, focused: bool) -> Color32 {
    if focused {
        palette.accent
    } else {
        palette.line
    }
}

/// Whether this HWND has opted into the native Wiz outline.
pub fn has_native_border(hwnd: isize) -> bool {
    border_token(hwnd as HWND) != 0
}

/// Whether Windows requests its own high-contrast frame colors.
pub fn high_contrast_enabled() -> bool {
    let mut contrast = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    // SAFETY: contrast is a correctly sized, writable HIGHCONTRASTW.
    let queried = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.cbSize,
            from_mut(&mut contrast).cast(),
            0,
        )
    };
    queried == 0 || contrast.dwFlags & HCF_HIGHCONTRASTON != 0
}

/// Colors the DWM outline while the app owns the window's border.
///
/// Keep the guard on the window thread and call [Self::update] during UI passes.
pub struct WindowBorder {
    hwnd: HWND,
    token: usize,
    border_readable: bool,
    applied_color: u32,
    rounded: bool,
}

impl WindowBorder {
    /// Attach to a decorated Win32 window on its owning thread.
    ///
    /// Call at startup for a window created by the app with its system border
    /// color. Windows can support setting the border color without supporting
    /// reading it, so the app must leave this attribute under the guard's
    /// exclusive control.
    pub fn install(window: &impl HasWindowHandle) -> Option<Self> {
        let RawWindowHandle::Win32(handle) = window.window_handle().ok()?.as_raw() else {
            return None;
        };
        let hwnd = handle.hwnd.get() as HWND;
        // SAFETY: the borrowed handle is live and these calls do not retain it.
        let (on_window_thread, style) = unsafe {
            (
                GetWindowThreadProcessId(hwnd, null_mut()) == GetCurrentThreadId(),
                GetWindowLongW(hwnd, GWL_STYLE) as u32,
            )
        };
        if !on_window_thread || style & WS_CHILD != 0 || style & (WS_CAPTION | WS_THICKFRAME) == 0 {
            return None;
        }

        get_attribute(hwnd, DWMWA_VISIBLE_FRAME_BORDER_THICKNESS)?;
        let border = get_attribute(hwnd, DWMWA_BORDER_COLOR);
        if border.is_some_and(|color| color != DWMWA_COLOR_DEFAULT)
            || has_native_border(hwnd as isize)
        {
            return None;
        }

        let token = NEXT_TOKEN.fetch_add(1, Ordering::Relaxed);
        // SAFETY: this is the HWND's own thread. The callback holds no Rust
        // state, so it remains safe if the window outlives the guard.
        if unsafe { SetWindowSubclass(hwnd, Some(subclass), SUBCLASS_ID, 0) } == 0 {
            return None;
        }
        // SAFETY: the property stores a generation as an opaque numeric value.
        // No allocation or pointer dereference is associated with it.
        if unsafe { SetPropW(hwnd, BORDER_PROPERTY, without_provenance_mut(token)) } == 0 {
            // SAFETY: this is still the HWND's own thread.
            unsafe { RemoveWindowSubclass(hwnd, Some(subclass), SUBCLASS_ID) };
            return None;
        }
        Some(Self {
            hwnd,
            token,
            border_readable: border.is_some(),
            applied_color: DWMWA_COLOR_DEFAULT,
            rounded: false,
        })
    }

    /// Follow the window's focus, current Wiz palette and Windows contrast setting.
    pub fn update(&mut self, context: &Context) {
        let focused = context.input(|input| input.viewport().focused.unwrap_or(input.focused));
        self.apply(&crate::palette(context), focused, high_contrast_enabled());
    }

    fn apply(&mut self, palette: &Palette, focused: bool, high_contrast: bool) {
        if !self.owns_window() {
            return;
        }
        if high_contrast {
            self.restore();
        } else if self.set_color(colorref(border_color(palette, focused))) {
            self.set_rounding(true);
        }
    }

    fn owns_window(&self) -> bool {
        // SAFETY: this reads the thread of an HWND without retaining it.
        let window_thread = unsafe { GetWindowThreadProcessId(self.hwnd, null_mut()) };
        // SAFETY: querying the current thread always succeeds.
        window_thread == unsafe { GetCurrentThreadId() } && border_token(self.hwnd) == self.token
    }

    fn set_color(&mut self, color: u32) -> bool {
        if self.border_readable
            && get_attribute(self.hwnd, DWMWA_BORDER_COLOR) != Some(self.applied_color)
        {
            return false;
        }
        if self.applied_color != color {
            if !set_attribute(self.hwnd, DWMWA_BORDER_COLOR, color) {
                return false;
            }
            self.applied_color = color;
        }
        true
    }

    fn set_rounding(&mut self, round: bool) {
        if self.rounded == round {
            return;
        }
        let (previous, next) = if round {
            (DWMWCP_DEFAULT, DWMWCP_ROUND)
        } else {
            (DWMWCP_ROUND, DWMWCP_DEFAULT)
        };
        if get_attribute(self.hwnd, DWMWA_WINDOW_CORNER_PREFERENCE) == Some(previous as u32)
            && set_attribute(self.hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, next as u32)
        {
            self.rounded = round;
        }
    }

    fn restore(&mut self) {
        self.set_color(DWMWA_COLOR_DEFAULT);
        self.set_rounding(false);
    }
}

impl Drop for WindowBorder {
    fn drop(&mut self) {
        if self.owns_window() {
            self.restore();
            // SAFETY: the window token confirms this is still our window.
            unsafe {
                RemovePropW(self.hwnd, BORDER_PROPERTY);
                RemoveWindowSubclass(self.hwnd, Some(subclass), SUBCLASS_ID);
            }
        }
    }
}

fn border_token(hwnd: HWND) -> usize {
    // SAFETY: this reads the HWND's property by its static, terminated name.
    unsafe { GetPropW(hwnd, BORDER_PROPERTY) as usize }
}

unsafe extern "system" fn subclass(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    id: usize,
    _data: usize,
) -> LRESULT {
    if message == WM_NCDESTROY {
        // SAFETY: this callback runs on the dying window's thread.
        unsafe {
            RemovePropW(hwnd, BORDER_PROPERTY);
            RemoveWindowSubclass(hwnd, Some(subclass), id);
        }
    }
    // SAFETY: these parameters come from the comctl32 subclass dispatcher.
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

fn colorref(color: Color32) -> u32 {
    u32::from_le_bytes([color.r(), color.g(), color.b(), 0])
}

fn get_attribute(hwnd: HWND, attribute: DWMWINDOWATTRIBUTE) -> Option<u32> {
    let mut value = 0_u32;
    // SAFETY: the attributes used here take a writable 32-bit value.
    let result =
        unsafe { DwmGetWindowAttribute(hwnd, attribute as u32, from_mut(&mut value).cast(), 4) };
    (result >= 0).then_some(value)
}

fn set_attribute(hwnd: HWND, attribute: DWMWINDOWATTRIBUTE, value: u32) -> bool {
    // SAFETY: the attributes used here take a readable 32-bit value.
    unsafe { DwmSetWindowAttribute(hwnd, attribute as u32, from_ref(&value).cast(), 4) >= 0 }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroIsize;
    use std::ptr::null;

    use raw_window_handle::{HandleError, Win32WindowHandle, WindowHandle};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, WS_OVERLAPPEDWINDOW,
    };

    use super::*;

    struct HiddenWindow(HWND);

    impl HiddenWindow {
        fn new() -> Self {
            let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
            // SAFETY: STATIC is a registered system class and all optional
            // arguments may be null. WS_VISIBLE is omitted.
            let hwnd = unsafe {
                CreateWindowExW(
                    0,
                    class.as_ptr(),
                    null(),
                    WS_OVERLAPPEDWINDOW,
                    0,
                    0,
                    400,
                    200,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    null(),
                )
            };
            assert!(!hwnd.is_null());
            Self(hwnd)
        }
    }

    impl HasWindowHandle for HiddenWindow {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            let handle = Win32WindowHandle::new(NonZeroIsize::new(self.0 as isize).unwrap());
            // SAFETY: this fixture owns the HWND for the duration of the borrow.
            Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(handle)) })
        }
    }

    impl Drop for HiddenWindow {
        fn drop(&mut self) {
            // SAFETY: the test created this window on the current thread.
            unsafe { DestroyWindow(self.0) };
        }
    }

    #[test]
    fn focus_and_contrast_follow_native_frame_lifecycle() {
        let window = HiddenWindow::new();
        let hwnd = window.0;
        let palette = crate::Product::SpaceWiz.palette();
        let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) };
        let mut border = WindowBorder::install(&window);
        if get_attribute(hwnd, DWMWA_VISIBLE_FRAME_BORDER_THICKNESS).is_none() {
            assert!(border.is_none());
            return;
        }
        let mut border = border.take().expect("Windows 11 DWM border");
        assert!(has_native_border(hwnd as isize));
        assert!(WindowBorder::install(&window).is_none());
        let original_rounding = get_attribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE);

        assert_eq!(colorref(Color32::from_rgb(0x12, 0x34, 0x56)), 0x00563412);
        border.apply(&palette, true, false);
        assert_eq!(border.applied_color, colorref(palette.accent));
        if original_rounding == Some(DWMWCP_DEFAULT as u32) {
            assert_eq!(
                get_attribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE),
                Some(DWMWCP_ROUND as u32)
            );
        }
        border.apply(&palette, false, false);
        assert_eq!(border.applied_color, colorref(palette.line));
        border.apply(&palette, true, true);
        assert_eq!(border.applied_color, DWMWA_COLOR_DEFAULT);
        assert_eq!(
            get_attribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE),
            original_rounding
        );

        border.apply(&palette, true, false);
        drop(border);
        assert!(!has_native_border(hwnd as isize));
        assert_eq!(
            get_attribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE),
            original_rounding
        );
        assert_eq!(unsafe { GetWindowLongW(hwnd, GWL_STYLE) }, style);

        let mut border = WindowBorder::install(&window).unwrap();
        drop(window);
        assert!(!border.owns_window());
        assert!(!has_native_border(hwnd as isize));
        border.apply(&palette, true, false);
        assert_eq!(border.applied_color, DWMWA_COLOR_DEFAULT);
    }
}
