#![allow(dead_code)]
use std::ffi::c_void;

pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HMENU = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HDROP = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HDC = *mut c_void;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type ATOM = u16;
pub type UINT = u32;
pub type DWORD = u32;
pub type BOOL = i32;
pub type COLORREF = u32;

pub const WS_OVERLAPPEDWINDOW: DWORD = 0x00CF0000;
pub const WS_POPUP: DWORD = 0x80000000;
pub const WS_VISIBLE: DWORD = 0x10000000;
pub const WS_CHILD: DWORD = 0x40000000;
pub const WS_BORDER: DWORD = 0x00800000;
pub const WS_TABSTOP: DWORD = 0x00010000;
pub const WS_EX_ACCEPTFILES: DWORD = 0x00000010;
pub const BS_PUSHBUTTON: DWORD = 0x00000000;
pub const BS_AUTOCHECKBOX: DWORD = 0x00000003;
pub const BS_GROUPBOX: DWORD = 0x00000007;
pub const BS_OWNERDRAW: DWORD = 0x0000000B;
pub const CBS_DROPDOWNLIST: DWORD = 0x0003;
pub const ES_NUMBER: DWORD = 0x2000;
pub const ES_CENTER: DWORD = 0x0001;
pub const ES_PASSWORD: DWORD = 0x0020;
pub const ES_AUTOHSCROLL: DWORD = 0x0080;
pub const SS_LEFT: DWORD = 0x00000000;
pub const SS_CENTER: DWORD = 0x00000001;
pub const SS_SUNKEN: DWORD = 0x00001000;
pub const SS_ETCHEDHORZ: DWORD = 0x00000010;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOW: i32 = 5;
pub const TRANSPARENT: i32 = 1;
pub const DT_CENTER: UINT = 0x0001;
pub const DT_VCENTER: UINT = 0x0004;
pub const DT_SINGLELINE: UINT = 0x0020;
pub const HTCAPTION: LRESULT = 2;

pub const WM_CREATE: UINT = 0x0001;
pub const WM_DESTROY: UINT = 0x0002;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_SETFONT: UINT = 0x0030;
pub const WM_DRAWITEM: UINT = 0x002B;
pub const WM_NCHITTEST: UINT = 0x0084;
pub const WM_CTLCOLORSTATIC: UINT = 0x0138;
pub const WM_CTLCOLORBTN: UINT = 0x0135;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_DROPFILES: UINT = 0x0233;
pub const WM_APP_DONE: UINT = 0x8001;
pub const BM_GETCHECK: UINT = 0x00F0;
pub const EM_SETPASSWORDCHAR: UINT = 0x00CC;
pub const CB_ADDSTRING: UINT = 0x0143;
pub const CB_SETCURSEL: UINT = 0x014E;
pub const CB_GETCURSEL: UINT = 0x0147;

pub const FR_PRIVATE: DWORD = 0x10;
pub const SND_ASYNC: DWORD = 0x0001;
pub const SND_NODEFAULT: DWORD = 0x0002;
pub const SND_MEMORY: DWORD = 0x0004;
pub const CREATE_NO_WINDOW: DWORD = 0x08000000;

#[repr(C)]
pub struct SYSTEMTIME {
    pub w_year: u16,
    pub w_month: u16,
    pub w_day_of_week: u16,
    pub w_day: u16,
    pub w_hour: u16,
    pub w_minute: u16,
    pub w_second: u16,
    pub w_milliseconds: u16,
}

#[repr(C)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct DRAWITEMSTRUCT {
    pub ctl_type: UINT,
    pub ctl_id: UINT,
    pub item_id: UINT,
    pub item_action: UINT,
    pub item_state: UINT,
    pub hwnd_item: HWND,
    pub h_dc: HDC,
    pub rc_item: RECT,
    pub item_data: usize,
}

#[repr(C)]
pub struct WNDCLASSW {
    pub style: UINT,
    pub lpfn_wnd_proc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
    pub cb_cls_extra: i32,
    pub cb_wnd_extra: i32,
    pub h_instance: HINSTANCE,
    pub h_icon: HICON,
    pub h_cursor: HCURSOR,
    pub hbr_background: HBRUSH,
    pub lpsz_menu_name: *const u16,
    pub lpsz_class_name: *const u16,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub w_param: WPARAM,
    pub l_param: LPARAM,
    pub time: DWORD,
    pub pt_x: i32,
    pub pt_y: i32,
}

#[repr(C)]
pub struct OPENFILENAMEW {
    pub l_struct_size: DWORD,
    pub hwnd_owner: HWND,
    pub h_instance: HINSTANCE,
    pub lpstr_filter: *const u16,
    pub lpstr_custom_filter: *mut u16,
    pub n_max_cust_filter: DWORD,
    pub n_filter_index: DWORD,
    pub lpstr_file: *mut u16,
    pub n_max_file: DWORD,
    pub lpstr_file_title: *mut u16,
    pub n_max_file_title: DWORD,
    pub lpstr_initial_dir: *const u16,
    pub lpstr_title: *const u16,
    pub flags: DWORD,
    pub n_file_offset: u16,
    pub n_file_extension: u16,
    pub lpstr_def_ext: *const u16,
    pub l_cust_data: LPARAM,
    pub lpfn_hook: Option<unsafe extern "system" fn()>,
    pub lp_template_name: *const u16,
    pub pv_reserved: *mut c_void,
    pub dw_reserved: DWORD,
    pub flags_ex: DWORD,
}

#[repr(C)]
pub struct BROWSEINFOW {
    pub hwnd_owner: HWND,
    pub pidl_root: *mut c_void,
    pub psz_display_name: *mut u16,
    pub lpsz_title: *const u16,
    pub ul_flags: UINT,
    pub lpfn: Option<unsafe extern "system" fn()>,
    pub l_param: LPARAM,
    pub i_image: i32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetLocalTime(lp_system_time: *mut SYSTEMTIME);
    pub fn LoadLibraryW(lp_lib_file_name: *const u16) -> HINSTANCE;
    pub fn GetProcAddress(h_module: HINSTANCE, lp_proc_name: *const u8) -> *const c_void;
}

#[link(name = "user32")]
unsafe extern "system" {
    pub fn SetProcessDPIAware() -> BOOL;
    pub fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
    pub fn RegisterClassW(lp_wnd_class: *const WNDCLASSW) -> ATOM;
    pub fn CreateWindowExW(
        dw_ex_style: DWORD,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: DWORD,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: HWND,
        h_menu: HMENU,
        h_instance: HINSTANCE,
        lp_param: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    pub fn GetMessageW(lp_msg: *mut MSG, hwnd: HWND, w_msg_filter_min: UINT, w_msg_filter_max: UINT) -> BOOL;
    pub fn TranslateMessage(lp_msg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(n_exit_code: i32);
    pub fn PostMessageW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> BOOL;
    pub fn LoadIconW(h_instance: HINSTANCE, lp_icon_name: *const u16) -> HICON;
    pub fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
    pub fn SendMessageW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    pub fn GetDlgItem(h_dlg: HWND, n_id_dlg_item: i32) -> HWND;
    pub fn GetWindowTextW(hwnd: HWND, lp_string: *mut u16, n_max_count: i32) -> i32;
    pub fn SetWindowTextW(hwnd: HWND, lp_string: *const u16) -> BOOL;
    pub fn ShowWindow(hwnd: HWND, n_cmd_show: i32) -> BOOL;
    pub fn EnableWindow(hwnd: HWND, b_enable: BOOL) -> BOOL;
    pub fn InvalidateRect(hwnd: HWND, lp_rect: *const c_void, b_erase: BOOL) -> BOOL;
    pub fn GetClientRect(hwnd: HWND, lp_rect: *mut RECT) -> BOOL;
    pub fn DestroyWindow(hwnd: HWND) -> BOOL;
    pub fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn FrameRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
    pub fn DrawTextW(hdc: HDC, lpch_text: *const u16, cch_text: i32, lprc: *mut RECT, format: UINT) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn AddFontResourceExW(name: *const u16, fl: DWORD, res: *mut c_void) -> i32;
    pub fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    pub fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn SetBkColor(hdc: HDC, color: COLORREF) -> COLORREF;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn CreateFontW(
        c_height: i32,
        c_width: i32,
        c_escapement: i32,
        c_orientation: i32,
        c_weight: i32,
        b_italic: DWORD,
        b_underline: DWORD,
        b_strike_out: DWORD,
        i_char_set: DWORD,
        i_out_precision: DWORD,
        i_clip_precision: DWORD,
        i_quality: DWORD,
        i_pitch_and_family: DWORD,
        psz_face_name: *const u16,
    ) -> HGDIOBJ;
}

#[link(name = "shell32")]
unsafe extern "system" {
    pub fn DragAcceptFiles(hwnd: HWND, f_accept: BOOL);
    pub fn DragQueryFileW(h_drop: HDROP, i_file: UINT, lpsz_file: *mut u16, cch: UINT) -> UINT;
    pub fn DragFinish(h_drop: HDROP);
    pub fn SHBrowseForFolderW(lpbi: *mut BROWSEINFOW) -> *mut c_void;
    pub fn SHGetPathFromIDListW(pidl: *mut c_void, psz_path: *mut u16) -> BOOL;
}

#[link(name = "ole32")]
unsafe extern "system" {
    pub fn CoTaskMemFree(pv: *mut c_void);
}

#[link(name = "comdlg32")]
unsafe extern "system" {
    pub fn GetOpenFileNameW(lpofn: *mut OPENFILENAMEW) -> BOOL;
}

#[link(name = "winmm")]
unsafe extern "system" {
    pub fn PlaySoundW(psz_sound: *const u16, hmod: HINSTANCE, fdw_sound: DWORD) -> BOOL;
}

pub const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub unsafe fn from_wide_ptr(ptr: *const u16, max_len: usize) -> String {
    let mut vec = Vec::new();
    let mut i = 0;
    while i < max_len {
        let ch = unsafe { *ptr.add(i) };
        if ch == 0 {
            break;
        }
        vec.push(ch);
        i += 1;
    }
    String::from_utf16_lossy(&vec)
}
