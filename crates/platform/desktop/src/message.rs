/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 15:46:01.903634
+ Revised: 	2026/12/28 19:51:07.111742
*/

//! A plain message of the system, for when the game itself can no longer draw one.

/// Shows a message and waits until it is closed. On systems without one it is only logged.
pub fn show_message(title: &str, text: &str) {
    tracing::error!("{title}: {text}");
    #[cfg(windows)]
    show(title, text);
}

#[cfg(windows)]
#[expect(unsafe_code, reason = "Windows has no safe way to show a message")]
fn show(title: &str, text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MessageBoxW,
    };
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (title, text) = (wide(title), wide(text));
    let kind = MB_OK | MB_ICONERROR | MB_SETFOREGROUND;
    // SAFETY: both texts end in a zero and live until the call returns; no owner window is given.
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), kind);
    }
}
