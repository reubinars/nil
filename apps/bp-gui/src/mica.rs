//! Real Mica on Windows 11 (ADR 0001): the DWM backdrop, in dark mode, under the
//! window's content. Checked by hand on Windows; elsewhere nil draws its own Mica.

use windows::Win32::Foundation::{HWND, TRUE};
use windows::Win32::Graphics::Dwm::{
    DWMSBT_MAINWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
};
use windows::Win32::UI::Controls::MARGINS;

use crate::theme::WindowBase;

/// Puts dark Mica behind the window `hwnd`, which must have been made transparent.
/// Returns the base the window then has: `Mica` where Windows took it, `Drawn` where it
/// did not (Windows 10 and Windows 11 before 22H2 reject the backdrop attribute).
pub fn enable(hwnd: isize) -> WindowBase {
    let hwnd = HWND(hwnd as *mut _);
    match unsafe { set_backdrop(hwnd) } {
        Ok(()) => WindowBase::Mica,
        Err(e) => {
            tracing::info!("no Mica, drawing the window base: {e}");
            WindowBase::Drawn
        }
    }
}

/// # Safety
/// `hwnd` is a live window of this process.
unsafe fn set_backdrop(hwnd: HWND) -> windows::core::Result<()> {
    let dark = TRUE;
    let backdrop = DWMSBT_MAINWINDOW;
    unsafe {
        // First, so a Windows that has no backdrop is left as it was.
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&raw const backdrop).cast(),
            size_of_val(&backdrop) as u32,
        )?;
        // The window has no system frame, so the backdrop has to be pulled into the
        // whole client area.
        let whole = MARGINS {
            cxLeftWidth: -1,
            cxRightWidth: -1,
            cyTopHeight: -1,
            cyBottomHeight: -1,
        };
        DwmExtendFrameIntoClientArea(hwnd, &whole)?;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark).cast(),
            size_of_val(&dark) as u32,
        )
    }
}
