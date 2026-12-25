use crate::winapi::*;
use std::ptr::{null, null_mut};
use std::sync::Mutex;

#[derive(Clone, PartialEq)]
pub enum Mode {
    Compress,
    Extract,
}

pub struct WizardState {
    pub active: bool,
    pub step: u8,
    pub mode: Mode,
    pub target_path: String,
    pub format: String,
    pub method: String,
    pub level: String,
    pub password: String,
    pub result_text: String,
}

impl WizardState {
    pub const fn new() -> Self {
        Self {
            active: false,
            step: 1,
            mode: Mode::Compress,
            target_path: String::new(),
            format: String::new(),
            method: String::new(),
            level: String::new(),
            password: String::new(),
            result_text: String::new(),
        }
    }

    pub fn start(&mut self) {
        self.active = true;
        self.step = 1;
        self.mode = Mode::Compress;
        self.target_path.clear();
        self.format = "7z".to_string();
        self.method = "zstd".to_string();
        self.level = "9".to_string();
        self.password.clear();
        self.result_text.clear();
    }

    pub fn summary(&self) -> String {
        let pw_text = if self.password.is_empty() { "なし" } else { "あり (AES-256保護)" };
        match self.mode {
            Mode::Compress => [
                "以下の設定でアーカイブを作成します:\n".to_string(),
                format!("  対象パス   : {}", self.target_path),
                format!("  出力形式   : .{} / 方式: {} (Lv.{})", self.format, self.method, self.level),
                format!("  パスワード : {}", pw_text),
                "\n開始するには [作成(C)] をクリックしてください。".to_string(),
            ]
            .join("\n"),
            Mode::Extract => [
                "以下のアーカイブを展開します:\n".to_string(),
                format!("  対象書庫   : {}", self.target_path),
                format!("  パスワード : {}", pw_text),
                "\n開始するには [展開(E)] をクリックしてください。".to_string(),
            ]
            .join("\n"),
        }
    }
}

pub static STATE: Mutex<WizardState> = Mutex::new(WizardState::new());

pub unsafe fn select_folder(hwnd: HWND) -> Option<String> {
    let title = to_wide("圧縮するフォルダを選択してください");
    let mut bi = BROWSEINFOW {
        hwnd_owner: hwnd,
        pidl_root: null_mut(),
        psz_display_name: null_mut(),
        lpsz_title: title.as_ptr(),
        ul_flags: 0x0040 | 0x0001,
        lpfn: None,
        l_param: 0,
        i_image: 0,
    };

    let pidl = unsafe { SHBrowseForFolderW(&mut bi) };
    if pidl.is_null() {
        return None;
    }

    let mut path_buf = [0u16; 1024];
    let ok = unsafe { SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr()) };
    unsafe { CoTaskMemFree(pidl) };

    if ok != 0 {
        Some(unsafe { from_wide_ptr(path_buf.as_ptr(), 1024) })
    } else {
        None
    }
}

pub unsafe fn select_file(hwnd: HWND, is_extract: bool) -> Option<String> {
    let mut file_buf = [0u16; 1024];
    let mut filter_wide: Vec<u16> = Vec::new();

    if is_extract {
        for part in [
            "アーカイブ (*.7z;*.zip;*.tar;*.gz;*.zst;*.rar;*.exe)",
            "*.7z;*.zip;*.tar;*.gz;*.tgz;*.zst;*.tzst;*.rar;*.xz;*.bz2;*.exe",
            "すべてのファイル (*.*)",
            "*.*",
        ] {
            filter_wide.extend(part.encode_utf16());
            filter_wide.push(0);
        }
    } else {
        for part in ["すべてのファイル (*.*)", "*.*"] {
            filter_wide.extend(part.encode_utf16());
            filter_wide.push(0);
        }
    }
    filter_wide.push(0);

    let mut ofn = OPENFILENAMEW {
        l_struct_size: std::mem::size_of::<OPENFILENAMEW>() as DWORD,
        hwnd_owner: hwnd,
        h_instance: null_mut(),
        lpstr_filter: filter_wide.as_ptr(),
        lpstr_custom_filter: null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: 1024,
        lpstr_file_title: null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: null(),
        lpstr_title: null(),
        flags: 0x00080000 | 0x00001000,
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: null(),
        l_cust_data: 0,
        lpfn_hook: None,
        lp_template_name: null(),
        pv_reserved: null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };

    if unsafe { GetOpenFileNameW(&mut ofn) } != 0 {
        Some(unsafe { from_wide_ptr(file_buf.as_ptr(), 1024) })
    } else {
        None
    }
}
