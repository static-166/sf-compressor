use crate::archive;
use crate::events;
use crate::notify;
use crate::pw_dialog;
use crate::sound::{self, SoundKind};
use crate::theme;
use crate::ui_controls;
use crate::winapi::*;
use crate::wizard::STATE;
use crate::wizard_ui::*;
use std::ptr::{null, null_mut};
use std::sync::Mutex;
use std::thread;

pub const ID_BTN_CLOSE: usize = 94;
pub const ID_HOME_TITLE: usize = 95;
pub const ID_HOME_SUB: usize = 96;
pub const ID_BTN_THEME: usize = 97;
pub const ID_GRP_OPT: usize = 99;
pub const ID_LBL_FMT: usize = 100;
pub const ID_COMBO_FMT: usize = 101;
pub const ID_LBL_METHOD: usize = 102;
pub const ID_COMBO_METHOD: usize = 103;
pub const ID_LBL_LEVEL: usize = 104;
pub const ID_EDIT_LEVEL: usize = 105;
pub const ID_LBL_PW: usize = 106;
pub const ID_EDIT_PW: usize = 107;
pub const ID_CHK_SHOW_PW: usize = 108;
pub const ID_BTN_COMPRESS: usize = 109;
pub const ID_BTN_EXTRACT: usize = 110;
pub const ID_BTN_WIZARD: usize = 111;
pub const ID_BTN_CHECK: usize = 112;
pub const ID_STATIC_STATUS: usize = 113;

const OPT_IDS: [usize; 9] = [
    ID_LBL_FMT,
    ID_COMBO_FMT,
    ID_LBL_METHOD,
    ID_COMBO_METHOD,
    ID_LBL_LEVEL,
    ID_EDIT_LEVEL,
    ID_LBL_PW,
    ID_EDIT_PW,
    ID_CHK_SHOW_PW,
];
const MAIN_ONLY: [usize; 10] = [
    ID_BTN_CLOSE,
    ID_HOME_TITLE,
    ID_HOME_SUB,
    ID_BTN_THEME,
    ID_GRP_OPT,
    ID_BTN_COMPRESS,
    ID_BTN_EXTRACT,
    ID_BTN_WIZARD,
    ID_BTN_CHECK,
    ID_STATIC_STATUS,
];
const WIZ_IDS: [usize; 10] = [
    ID_WIZ_HDR_TITLE,
    ID_WIZ_HDR_SUB,
    ID_WIZ_LINE_TOP,
    ID_WIZ_BODY,
    ID_WIZ_OPT1,
    ID_WIZ_OPT2,
    ID_WIZ_LINE_BOT,
    ID_WIZ_BACK,
    ID_WIZ_NEXT,
    ID_WIZ_EXIT,
];

static LAST_RESULT: Mutex<(bool, String, String)> = Mutex::new((true, String::new(), String::new()));

pub unsafe fn get_settings(hwnd: HWND) -> (String, String, String, String) {
    let fmt_idx = unsafe { SendMessageW(GetDlgItem(hwnd, ID_COMBO_FMT as i32), CB_GETCURSEL, 0, 0) };
    let format = match fmt_idx {
        1 => "sfx",
        2 => "zip",
        3 => "tar",
        4 => "zst",
        _ => "7z",
    }
    .to_string();

    let m_idx = unsafe { SendMessageW(GetDlgItem(hwnd, ID_COMBO_METHOD as i32), CB_GETCURSEL, 0, 0) };
    let method = match m_idx {
        1 => "lzma2",
        2 => "brotli",
        3 => "lz4",
        4 => "lz5",
        5 => "lizard",
        6 => "ppmd",
        7 => "bzip2",
        8 => "deflate",
        _ => "zstd",
    }
    .to_string();

    let mut lv_buf = [0u16; 16];
    unsafe { GetWindowTextW(GetDlgItem(hwnd, ID_EDIT_LEVEL as i32), lv_buf.as_mut_ptr(), 16) };
    let s = unsafe { from_wide_ptr(lv_buf.as_ptr(), 16) };
    let level = if s.trim().is_empty() { "9".to_string() } else { s.trim().to_string() };

    let mut pw_buf = [0u16; 256];
    unsafe { GetWindowTextW(GetDlgItem(hwnd, ID_EDIT_PW as i32), pw_buf.as_mut_ptr(), 256) };
    let password = unsafe { from_wide_ptr(pw_buf.as_ptr(), 256) };

    (format, method, level, password)
}

pub unsafe fn run_compress(hwnd: HWND, path: &str, fmt: &str, m: &str, l: &str, pw: &str) {
    unsafe { set_text(hwnd, ID_STATIC_STATUS, &format!("圧縮を作成しています ({} / 圧縮率 {})...\n対象: {}", m, l, path)) };
    let hwnd_val = hwnd as usize;
    let p = path.to_string();
    let f = fmt.to_string();
    let method = m.to_string();
    let level = l.to_string();
    let pass = pw.to_string();

    thread::spawn(move || {
        let res = archive::compress(&p, &f, &method, &level, &pass);
        {
            let mut lock = LAST_RESULT.lock().unwrap();
            match res {
                Ok(out) => *lock = (true, format!("作成完了: {}", out), out),
                Err(err) => *lock = (false, "作成エラー".to_string(), err),
            }
        }
        unsafe { PostMessageW(hwnd_val as HWND, WM_APP_DONE, 1, 0) };
    });
}

pub unsafe fn run_extract(hwnd: HWND, path: &str, pw: &str) {
    let mut actual_pw = pw.to_string();
    if actual_pw.is_empty() && archive::needs_password(path) {
        match pw_dialog::prompt_password(hwnd) {
            std::option::Option::Some(entered) => actual_pw = entered,
            std::option::Option::None => {
                unsafe { set_text(hwnd, ID_STATIC_STATUS, "展開をキャンセルしました") };
                return;
            }
        }
    }

    unsafe { set_text(hwnd, ID_STATIC_STATUS, &format!("ファイルを展開しています...\n対象: {}", path)) };
    let hwnd_val = hwnd as usize;
    let p = path.to_string();

    thread::spawn(move || {
        let res = archive::extract(&p, &actual_pw);
        {
            let mut lock = LAST_RESULT.lock().unwrap();
            match res {
                Ok(out) => *lock = (true, format!("展開完了: {}", out), out),
                Err(err) => *lock = (false, "展開エラー".to_string(), err),
            }
        }
        unsafe { PostMessageW(hwnd_val as HWND, WM_APP_DONE, 0, 0) };
    });
}

pub unsafe fn refresh_view(hwnd: HWND) {
    let active = STATE.lock().unwrap().active;
    if !active {
        for &id in &OPT_IDS {
            unsafe { set_visible(hwnd, id, true) };
        }
        for &id in &MAIN_ONLY {
            unsafe { set_visible(hwnd, id, true) };
        }
        for &id in &WIZ_IDS {
            unsafe { set_visible(hwnd, id, false) };
        }
    } else {
        for &id in &MAIN_ONLY {
            unsafe { set_visible(hwnd, id, false) };
        }
        unsafe { update_wizard_view(hwnd, &OPT_IDS) };
    }
    unsafe { InvalidateRect(hwnd, null_mut(), 1) };
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            unsafe {
                DragAcceptFiles(hwnd, 1);
                ui_controls::create_all_controls(hwnd);
                refresh_view(hwnd);
                let (_, report) = archive::self_check();
                set_text(hwnd, ID_STATIC_STATUS, &report);
            }
            0
        }
        WM_ERASEBKGND => {
            unsafe { theme::erase_window_bg(hwnd, w_param as HDC) };
            1
        }
        WM_NCHITTEST => {
            let hit = unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) };
            if hit == 1 { HTCAPTION } else { hit }
        }
        WM_DRAWITEM => {
            let dis = unsafe { &*(l_param as *const DRAWITEMSTRUCT) };
            unsafe { theme::draw_owner_button(dis) };
            1
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            let hdc = w_param as HDC;
            unsafe {
                SetTextColor(hdc, theme::text_color());
                SetBkColor(hdc, theme::bg_color());
                CreateSolidBrush(theme::bg_color()) as LRESULT
            }
        }
        WM_COMMAND => {
            unsafe { events::on_command(hwnd, w_param & 0xFFFF) };
            0
        }
        WM_DROPFILES => {
            unsafe { events::on_dropfiles(hwnd, w_param as HDROP) };
            0
        }
        WM_APP_DONE => {
            let (ok, status, detail) = LAST_RESULT.lock().unwrap().clone();
            sound::play(if ok { SoundKind::Done } else { SoundKind::Error });
            let title = if ok {
                if w_param == 1 { "圧縮完了 (sf-compressor)" } else { "展開完了 (sf-compressor)" }
            } else {
                "エラー (sf-compressor)"
            };
            unsafe { set_text(hwnd, ID_STATIC_STATUS, &status) };
            notify::send(title, &detail);
            0
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
    }
}

pub fn run() {
    theme::init_theme();
    unsafe {
        SetProcessDPIAware();
        let h_instance = GetModuleHandleW(null());
        let class_name = to_wide("SfCompressorWindowClass");
        let window_name = to_wide("sf-compressor");

        let wc = WNDCLASSW {
            style: 0,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance,
            h_icon: LoadIconW(h_instance, 1 as *const u16),
            h_cursor: LoadCursorW(null_mut(), 32512 as *const u16),
            hbr_background: CreateSolidBrush(theme::bg_color()),
            lpsz_menu_name: null(),
            lpsz_class_name: class_name.as_ptr(),
        };

        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WS_EX_ACCEPTFILES,
            class_name.as_ptr(),
            window_name.as_ptr(),
            WS_POPUP | WS_BORDER | WS_VISIBLE,
            180,
            180,
            602,
            375,
            null_mut(),
            null_mut(),
            h_instance,
            null_mut(),
        );

        if hwnd.is_null() {
            return;
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
