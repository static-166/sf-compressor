use crate::winapi::*;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const ID_PW_EDIT: usize = 301;
const ID_PW_OK: usize = 302;
const ID_PW_CANCEL: usize = 303;
const WM_GETTEXT: UINT = 0x000D;

static EDIT_HANDLE: AtomicUsize = AtomicUsize::new(0);
static DIALOG_RESULT: Mutex<(bool, std::option::Option<String>)> = Mutex::new((false, std::option::Option::None));

unsafe extern "system" fn dlg_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            unsafe {
                let inst = GetModuleHandleW(null());
                let font = CreateFontW(19, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, to_wide("Yu Gothic UI").as_ptr());

                let lbl = CreateWindowExW(
                    0,
                    to_wide("STATIC").as_ptr(),
                    to_wide("パスワードが設定されています。入力してください:").as_ptr(),
                    WS_CHILD | WS_VISIBLE | SS_LEFT,
                    20, 18, 360, 24,
                    hwnd, null_mut(), inst, null_mut(),
                );
                SendMessageW(lbl, WM_SETFONT, font as WPARAM, 1);

                let edit = CreateWindowExW(
                    0,
                    to_wide("EDIT").as_ptr(),
                    to_wide("").as_ptr(),
                    WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | ES_PASSWORD | ES_AUTOHSCROLL,
                    20, 48, 360, 28,
                    hwnd, ID_PW_EDIT as HMENU, inst, null_mut(),
                );
                SendMessageW(edit, WM_SETFONT, font as WPARAM, 1);
                SendMessageW(edit, EM_SETPASSWORDCHAR, 0x25CF, 0);
                EDIT_HANDLE.store(edit as usize, Ordering::SeqCst);

                let btn_ok = CreateWindowExW(
                    0,
                    to_wide("BUTTON").as_ptr(),
                    to_wide("OK").as_ptr(),
                    WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                    190, 90, 90, 32,
                    hwnd, ID_PW_OK as HMENU, inst, null_mut(),
                );
                SendMessageW(btn_ok, WM_SETFONT, font as WPARAM, 1);

                let btn_cancel = CreateWindowExW(
                    0,
                    to_wide("BUTTON").as_ptr(),
                    to_wide("キャンセル").as_ptr(),
                    WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                    290, 90, 90, 32,
                    hwnd, ID_PW_CANCEL as HMENU, inst, null_mut(),
                );
                SendMessageW(btn_cancel, WM_SETFONT, font as WPARAM, 1);
            }
            0
        }
        WM_COMMAND => {
            let id = w_param & 0xFFFF;
            if id == ID_PW_OK {
                let edit = EDIT_HANDLE.load(Ordering::SeqCst) as HWND;
                let mut buf = [0u16; 512];
                unsafe { SendMessageW(edit, WM_GETTEXT, 512, buf.as_mut_ptr() as LPARAM) };
                let pw = unsafe { from_wide_ptr(buf.as_ptr(), 512) };
                *DIALOG_RESULT.lock().unwrap() = (true, std::option::Option::Some(pw));
                unsafe { DestroyWindow(hwnd) };
            } else if id == ID_PW_CANCEL {
                *DIALOG_RESULT.lock().unwrap() = (true, std::option::Option::None);
                unsafe { DestroyWindow(hwnd) };
            }
            0
        }
        WM_DESTROY => {
            let mut res = DIALOG_RESULT.lock().unwrap();
            if !res.0 {
                *res = (true, std::option::Option::None);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
    }
}

pub fn prompt_password(parent: HWND) -> std::option::Option<String> {
    EDIT_HANDLE.store(0, Ordering::SeqCst);
    *DIALOG_RESULT.lock().unwrap() = (false, std::option::Option::None);

    unsafe {
        let inst = GetModuleHandleW(null());
        let cls = to_wide("SfCompressorPwDialog");
        let wc = WNDCLASSW {
            style: 0,
            lpfn_wnd_proc: Some(dlg_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: inst,
            h_icon: null_mut(),
            h_cursor: LoadCursorW(null_mut(), 32512 as *const u16),
            hbr_background: 6 as HBRUSH,
            lpsz_menu_name: null(),
            lpsz_class_name: cls.as_ptr(),
        };
        RegisterClassW(&wc);

        let dlg = CreateWindowExW(
            0,
            cls.as_ptr(),
            to_wide("パスワード入力 - sf-compressor").as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            260, 260, 415, 175,
            parent,
            null_mut(),
            inst,
            null_mut(),
        );

        if dlg.is_null() {
            return std::option::Option::None;
        }

        let mut msg: MSG = std::mem::zeroed();
        while !DIALOG_RESULT.lock().unwrap().0 && GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == 0x0100 && msg.w_param == 0x0D {
                SendMessageW(dlg, WM_COMMAND, ID_PW_OK, 0);
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    DIALOG_RESULT.lock().unwrap().1.clone()
}
