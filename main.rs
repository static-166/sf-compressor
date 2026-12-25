#![windows_subsystem = "windows"]

mod events;
mod pw_dialog;
mod theme;
mod ui;
mod ui_controls;
mod winapi;
mod wizard;
mod wizard_ui;

use std::env;
use std::ptr::null_mut;

mod sound {
    use crate::winapi::{to_wide, GetProcAddress, LoadLibraryW, HINSTANCE};
    use std::env;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Clone, Copy)]
    pub enum SoundKind {
        Click = 0,
        Next = 1,
        Done = 2,
        Error = 3,
    }

    static DLL: AtomicUsize = AtomicUsize::new(0);

    pub fn play(kind: SoundKind) {
        let mut h = DLL.load(Ordering::Relaxed);
        if h == 0 {
            let dll_path = env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.join("sound.dll")))
                .unwrap_or_else(|| "sound.dll".into());
            h = unsafe { LoadLibraryW(to_wide(&dll_path.to_string_lossy()).as_ptr()) } as usize;
            if h == 0 {
                return;
            }
            DLL.store(h, Ordering::Relaxed);
        }
        let p = unsafe { GetProcAddress(h as HINSTANCE, b"sfc_play_sound\0".as_ptr()) };
        if !p.is_null() {
            let f: extern "C" fn(u32) = unsafe { std::mem::transmute(p) };
            f(kind as u32);
        }
    }
}

mod notify {
    use crate::winapi::{to_wide, GetProcAddress, LoadLibraryW, HINSTANCE};
    use std::env;
    use std::ffi::CString;
    use std::os::raw::c_char;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static DLL: AtomicUsize = AtomicUsize::new(0);

    pub fn send(title: &str, body: &str) {
        let mut h = DLL.load(Ordering::Relaxed);
        if h == 0 {
            let dll_path = env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.join("notify.dll")))
                .unwrap_or_else(|| "notify.dll".into());
            h = unsafe { LoadLibraryW(to_wide(&dll_path.to_string_lossy()).as_ptr()) } as usize;
            if h == 0 {
                return;
            }
            DLL.store(h, Ordering::Relaxed);
        }
        let p = unsafe { GetProcAddress(h as HINSTANCE, b"sfc_notify_send\0".as_ptr()) };
        if !p.is_null() {
            let t = CString::new(title.replace('\0', " ")).unwrap_or_default();
            let b = CString::new(body.replace('\0', " ")).unwrap_or_default();
            let f: unsafe extern "C" fn(*const c_char, *const c_char) = unsafe { std::mem::transmute(p) };
            unsafe { f(t.as_ptr(), b.as_ptr()) };
        }
    }
}

mod archive {
    use crate::winapi::{to_wide, GetProcAddress, LoadLibraryW, HINSTANCE};
    use std::env;
    use std::ffi::{CStr, CString};
    use std::os::raw::c_char;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static DLL: AtomicUsize = AtomicUsize::new(0);

    fn dll() -> HINSTANCE {
        let mut h = DLL.load(Ordering::Relaxed);
        if h == 0 {
            let dll_path = env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.join("archive.dll")))
                .unwrap_or_else(|| "archive.dll".into());
            h = unsafe { LoadLibraryW(to_wide(&dll_path.to_string_lossy()).as_ptr()) } as usize;
            DLL.store(h, Ordering::Relaxed);
        }
        h as HINSTANCE
    }

    pub fn is_archive(path: &str) -> bool {
        let h = dll();
        if h.is_null() {
            return false;
        }
        let p = unsafe { GetProcAddress(h, b"sfc_is_archive\0".as_ptr()) };
        if p.is_null() {
            return false;
        }
        let c = CString::new(path).unwrap_or_default();
        let f: unsafe extern "C" fn(*const c_char) -> i32 = unsafe { std::mem::transmute(p) };
        unsafe { f(c.as_ptr()) != 0 }
    }

    pub fn needs_password(path: &str) -> bool {
        let h = dll();
        if h.is_null() {
            return false;
        }
        let p = unsafe { GetProcAddress(h, b"sfc_needs_password\0".as_ptr()) };
        if p.is_null() {
            return false;
        }
        let c = CString::new(path).unwrap_or_default();
        let f: unsafe extern "C" fn(*const c_char) -> i32 = unsafe { std::mem::transmute(p) };
        unsafe { f(c.as_ptr()) != 0 }
    }

    pub fn compress(input: &str, fmt: &str, method: &str, level: &str, pw: &str) -> Result<String, String> {
        let h = dll();
        if h.is_null() {
            return Err("必要なプログラムファイルが見つかりません。".to_string());
        }
        let p = unsafe { GetProcAddress(h, b"sfc_compress\0".as_ptr()) };
        let f: unsafe extern "C" fn(*const c_char, *const c_char, *const c_char, *const c_char, *const c_char, *mut c_char, usize) -> i32 =
            unsafe { std::mem::transmute(p) };
        let (ci, cf, cm, cl, cp) = (
            CString::new(input).unwrap_or_default(),
            CString::new(fmt).unwrap_or_default(),
            CString::new(method).unwrap_or_default(),
            CString::new(level).unwrap_or_default(),
            CString::new(pw).unwrap_or_default(),
        );
        let mut buf = [0i8; 2048];
        let ok = unsafe { f(ci.as_ptr(), cf.as_ptr(), cm.as_ptr(), cl.as_ptr(), cp.as_ptr(), buf.as_mut_ptr(), 2048) };
        let msg = unsafe { CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned() };
        if ok != 0 { Ok(msg) } else { Err(msg) }
    }

    pub fn extract(arc: &str, pw: &str) -> Result<String, String> {
        let h = dll();
        if h.is_null() {
            return Err("必要なプログラムファイルが見つかりません。".to_string());
        }
        let p = unsafe { GetProcAddress(h, b"sfc_extract\0".as_ptr()) };
        let f: unsafe extern "C" fn(*const c_char, *const c_char, *mut c_char, usize) -> i32 =
            unsafe { std::mem::transmute(p) };
        let (ca, cp) = (CString::new(arc).unwrap_or_default(), CString::new(pw).unwrap_or_default());
        let mut buf = [0i8; 2048];
        let ok = unsafe { f(ca.as_ptr(), cp.as_ptr(), buf.as_mut_ptr(), 2048) };
        let msg = unsafe { CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned() };
        if ok != 0 { Ok(msg) } else { Err(msg) }
    }

    pub fn self_check() -> (bool, String) {
        let h = dll();
        if h.is_null() {
            return (false, "▲ 必要なプログラムファイルが見つかりません。".to_string());
        }
        let p = unsafe { GetProcAddress(h, b"sfc_self_check\0".as_ptr()) };
        let f: unsafe extern "C" fn(*mut c_char, usize) -> i32 = unsafe { std::mem::transmute(p) };
        let mut buf = [0i8; 2048];
        let ok = unsafe { f(buf.as_mut_ptr(), 2048) };
        let msg = unsafe { CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned() };
        (ok != 0, msg)
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if !args.is_empty() {
        if args[0] == "--check" || args[0] == "-check" {
            let (ok, report) = archive::self_check();
            let title = if ok { "状態確認 (sf-compressor)" } else { "要確認 (sf-compressor)" };
            notify::send(title, &report);
            return;
        }

        for path in args {
            if archive::is_archive(&path) {
                let mut pw = String::new();
                if archive::needs_password(&path) {
                    match pw_dialog::prompt_password(null_mut()) {
                        std::option::Option::Some(entered) => pw = entered,
                        std::option::Option::None => continue,
                    }
                }
                match archive::extract(&path, &pw) {
                    Ok(out) => notify::send("展開完了 (sf-compressor)", &out),
                    Err(err) => notify::send("展開エラー (sf-compressor)", &err),
                }
            } else {
                match archive::compress(&path, "7z", "zstd", "9", "") {
                    Ok(out) => notify::send("圧縮完了 (sf-compressor)", &out),
                    Err(err) => notify::send("圧縮エラー (sf-compressor)", &err),
                }
            }
        }
        return;
    }

    ui::run();
}
