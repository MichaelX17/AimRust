//! Sets the Win32 `ICON_SMALL` and `ICON_BIG` on the application's window(s)
//! from the embedded `.exe` icon resource (ID 1), so the titlebar, taskbar,
//! and Alt+Tab switcher display the AimRust icon instead of the Windows default.

#[cfg(target_os = "windows")]
pub fn apply_process_window_icon() {
    win32::apply();
}

#[cfg(not(target_os = "windows"))]
pub fn apply_process_window_icon() {}

#[cfg(target_os = "windows")]
mod win32 {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    const IMAGE_ICON: u32 = 1;
    const LR_DEFAULTCOLOR: u32 = 0x0000;
    const LR_SHARED: u32 = 0x8000;
    const WM_SETICON: u32 = 0x0080;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    const SM_CXICON: i32 = 11;
    const SM_CYICON: i32 = 12;
    const SM_CXSMICON: i32 = 49;
    const SM_CYSMICON: i32 = 50;

    #[repr(C)]
    struct IconHandles {
        pid: u32,
        small: *mut c_void,
        big: *mut c_void,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(lp_module_name: *const u16) -> *mut c_void;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetSystemMetrics(n_index: i32) -> i32;
        fn LoadImageW(
            h_inst: *mut c_void,
            name: *const u16,
            img_type: u32,
            cx: i32,
            cy: i32,
            fu_load: u32,
        ) -> *mut c_void;
        fn EnumWindows(
            lp_enum_func: unsafe extern "system" fn(*mut c_void, isize) -> i32,
            l_param: isize,
        ) -> i32;
        fn GetWindowThreadProcessId(h_wnd: *mut c_void, lpdw_process_id: *mut u32) -> u32;
        fn PostMessageW(h_wnd: *mut c_void, msg: u32, w_param: usize, l_param: isize) -> i32;
    }

    unsafe extern "system" fn enum_window_proc(hwnd: *mut c_void, lparam: isize) -> i32 {
        if lparam == 0 {
            return 0;
        }
        // SAFETY: `lparam` points to a stack-pinned `IconHandles` for the duration of `EnumWindows`.
        let handles = unsafe { &*(lparam as *const IconHandles) };
        let mut wnd_pid: u32 = 0;
        // SAFETY: `hwnd` is a valid window handle provided by `EnumWindows` and `wnd_pid` is writable.
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut wnd_pid);
        }
        if wnd_pid == handles.pid {
            // Use `PostMessageW` (asynchronous) rather than `SendMessageW` (synchronous):
            // `reveal_primary_window` runs on a Bevy worker thread while the winit main thread
            // is blocked waiting for the `PostUpdate` schedule to finish, so a cross-thread
            // `SendMessageW` deadlocks permanently before `window.visible = true` is reached.
            if !handles.small.is_null() {
                // SAFETY: `hwnd` belongs to this process and `handles.small` is a valid shared HICON
                // (`LR_SHARED`), so it remains valid until the main thread pumps `WM_SETICON`.
                unsafe {
                    PostMessageW(hwnd, WM_SETICON, ICON_SMALL, handles.small as isize);
                }
            }
            if !handles.big.is_null() {
                // SAFETY: `hwnd` belongs to this process and `handles.big` is a valid shared HICON
                // (`LR_SHARED`), so it remains valid until the main thread pumps `WM_SETICON`.
                unsafe {
                    PostMessageW(hwnd, WM_SETICON, ICON_BIG, handles.big as isize);
                }
            }
        }
        1
    }

    pub fn apply() {
        // Resource ID 1 matches `1 ICON "..."` in `build.rs` (MAKEINTRESOURCEW(1)).
        let res_id = std::ptr::without_provenance::<u16>(1);
        // SAFETY: Standard Win32 calls using the current module handle and shared icon handles.
        unsafe {
            let hmodule = GetModuleHandleW(null_mut());
            if hmodule.is_null() {
                return;
            }
            let sm_w = GetSystemMetrics(SM_CXSMICON).max(16);
            let sm_h = GetSystemMetrics(SM_CYSMICON).max(16);
            let lg_w = GetSystemMetrics(SM_CXICON).max(32);
            let lg_h = GetSystemMetrics(SM_CYICON).max(32);

            let small = LoadImageW(
                hmodule,
                res_id,
                IMAGE_ICON,
                sm_w,
                sm_h,
                LR_DEFAULTCOLOR | LR_SHARED,
            );
            let big = LoadImageW(
                hmodule,
                res_id,
                IMAGE_ICON,
                lg_w,
                lg_h,
                LR_DEFAULTCOLOR | LR_SHARED,
            );
            if small.is_null() && big.is_null() {
                return;
            }

            let handles = IconHandles {
                pid: std::process::id(),
                small,
                big,
            };
            EnumWindows(enum_window_proc, &handles as *const IconHandles as isize);
        }
    }
}
