use windows::core::{w, Result};
use windows::Win32::Foundation::{
    HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW,
    DefWindowProcW,
    RegisterClassW,
    ShowWindow,
    CW_USEDEFAULT,
    SW_SHOW,
    WNDCLASSW,
    WINDOW_EX_STYLE,
    WS_OVERLAPPEDWINDOW,
};

use rp_media::windows::{MfSink, PresentOptions};

pub fn create() -> Result<HWND> {
    unsafe {
        let instance = GetModuleHandleW(None)?.into();

        let class = WNDCLASSW {
            lpfnWndProc: Some(gameplay_window_proc),
            hInstance: instance,
            lpszClassName: w!("NovaPlayGameplayWindow"),
            ..Default::default()
        };

        if RegisterClassW(&class) == 0 {
            return Err(windows::core::Error::from_win32());
        }

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("NovaPlayGameplayWindow"),
            w!("NovaPlay Gameplay"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1280,
            720,
            None,
            None,
            Some(instance),
            None,
        )?;

        ShowWindow(hwnd, SW_SHOW);

        Ok(hwnd)
    }
}

pub fn create_video_sink(
    hwnd: HWND,
) -> rp_media::Result<MfSink> {
    unsafe {
        MfSink::with_hwnd(
            windows02::Win32::Foundation::HWND(hwnd.0),
            PresentOptions::default(),
        )
    }
}

unsafe extern "system" fn gameplay_window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        DefWindowProcW(hwnd, message, wparam, lparam)
    }
}
