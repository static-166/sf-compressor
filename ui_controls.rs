use crate::ui::*;
use crate::winapi::*;
use crate::wizard_ui::*;
use std::env;
use std::ptr::{null, null_mut};

pub unsafe fn load_custom_fonts() -> (HGDIOBJ, HGDIOBJ) {
    let mut loaded = false;
    if let Ok(exe_path) = env::current_exe() {
        if let Some(dir) = exe_path.parent() {
            let font_path = dir.join("Font").join("Main.ttc");
            if font_path.exists() {
                let w_path = to_wide(&font_path.to_string_lossy());
                if unsafe { AddFontResourceExW(w_path.as_ptr(), FR_PRIVATE, null_mut()) } > 0 {
                    loaded = true;
                }
            }
        }
    }

    if loaded {
        let face = to_wide("Noto Sans JP");
        let regular = unsafe { CreateFontW(20, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr()) };
        let bold = unsafe { CreateFontW(25, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr()) };
        if !regular.is_null() && !bold.is_null() {
            return (regular, bold);
        }
    }

    let fallback = unsafe { CreateFontW(18, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, to_wide("Yu Gothic UI").as_ptr()) };
    let fallback_bold = unsafe { CreateFontW(22, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, to_wide("Yu Gothic UI").as_ptr()) };
    (fallback, fallback_bold)
}

unsafe fn add_ctrl(cls: &str, text: &str, style: DWORD, x: i32, y: i32, w: i32, h: i32, p: HWND, id: usize, inst: HINSTANCE, font: HGDIOBJ) -> HWND {
    let c = to_wide(cls);
    let t = to_wide(text);
    unsafe {
        let ctrl = CreateWindowExW(0, c.as_ptr(), t.as_ptr(), WS_CHILD | WS_VISIBLE | style, x, y, w, h, p, id as HMENU, inst, null_mut());
        SendMessageW(ctrl, WM_SETFONT, font as WPARAM, 1);
        ctrl
    }
}

pub unsafe fn create_all_controls(hwnd: HWND) {
    unsafe {
        let inst = GetModuleHandleW(null());
        let (font, bold_font) = load_custom_fonts();

        add_ctrl("STATIC", "sf-compressor", SS_LEFT, 22, 14, 300, 28, hwnd, ID_HOME_TITLE, inst, bold_font);
        add_ctrl("STATIC", "高圧縮アーカイブ作成・展開ツール", SS_LEFT, 22, 42, 385, 22, hwnd, ID_HOME_SUB, inst, font);
        add_ctrl("BUTTON", "テーマ切替", BS_OWNERDRAW, 412, 16, 110, 38, hwnd, ID_BTN_THEME, inst, font);
        add_ctrl("BUTTON", "×", BS_OWNERDRAW, 530, 16, 48, 38, hwnd, ID_BTN_CLOSE, inst, bold_font);

        add_ctrl("BUTTON", "＋ 圧縮する", BS_OWNERDRAW, 22, 74, 134, 48, hwnd, ID_BTN_COMPRESS, inst, bold_font);
        add_ctrl("BUTTON", "▼ 解凍する", BS_OWNERDRAW, 164, 74, 134, 48, hwnd, ID_BTN_EXTRACT, inst, bold_font);
        add_ctrl("BUTTON", "≫ ウィザード", BS_OWNERDRAW, 306, 74, 144, 48, hwnd, ID_BTN_WIZARD, inst, bold_font);
        add_ctrl("BUTTON", "✓ 状態確認", BS_OWNERDRAW, 458, 74, 120, 48, hwnd, ID_BTN_CHECK, inst, bold_font);

        add_ctrl("BUTTON", "圧縮・パスワード設定", BS_GROUPBOX, 22, 132, 556, 106, hwnd, ID_GRP_OPT, inst, font);
        add_ctrl("STATIC", "形式:", SS_LEFT, 36, 162, 44, 24, hwnd, ID_LBL_FMT, inst, font);
        let fmt_cb = add_ctrl("COMBOBOX", "", CBS_DROPDOWNLIST, 82, 158, 130, 180, hwnd, ID_COMBO_FMT, inst, font);
        for item in ["7z (.7z)", "自己解凍 (.exe)", "ZIP (.zip)", "TAR (.tar)", "Zstd (.zst)"] {
            SendMessageW(fmt_cb, CB_ADDSTRING, 0, to_wide(item).as_ptr() as LPARAM);
        }
        SendMessageW(fmt_cb, CB_SETCURSEL, 0, 0);

        add_ctrl("STATIC", "方式:", SS_LEFT, 224, 162, 44, 24, hwnd, ID_LBL_METHOD, inst, font);
        let m_cb = add_ctrl("COMBOBOX", "", CBS_DROPDOWNLIST, 270, 158, 122, 240, hwnd, ID_COMBO_METHOD, inst, font);
        for item in ["zstd", "lzma2", "brotli", "lz4", "lz5", "lizard", "ppmd", "bzip2", "deflate"] {
            SendMessageW(m_cb, CB_ADDSTRING, 0, to_wide(item).as_ptr() as LPARAM);
        }
        SendMessageW(m_cb, CB_SETCURSEL, 0, 0);

        add_ctrl("STATIC", "圧縮率:", SS_LEFT, 404, 162, 74, 24, hwnd, ID_LBL_LEVEL, inst, font);
        add_ctrl("EDIT", "9", WS_BORDER | WS_TABSTOP | ES_NUMBER | ES_CENTER, 482, 158, 54, 26, hwnd, ID_EDIT_LEVEL, inst, font);

        add_ctrl("STATIC", "パスワード:", SS_LEFT, 36, 198, 92, 24, hwnd, ID_LBL_PW, inst, font);
        let pw_edit = add_ctrl("EDIT", "", WS_BORDER | WS_TABSTOP | ES_PASSWORD | ES_AUTOHSCROLL, 132, 194, 336, 26, hwnd, ID_EDIT_PW, inst, font);
        SendMessageW(pw_edit, EM_SETPASSWORDCHAR, 0x25CF, 0);
        add_ctrl("BUTTON", "表示", BS_AUTOCHECKBOX, 478, 196, 74, 24, hwnd, ID_CHK_SHOW_PW, inst, font);

        add_ctrl("STATIC", "準備完了", SS_CENTER | SS_SUNKEN, 22, 248, 556, 104, hwnd, ID_STATIC_STATUS, inst, font);

        add_ctrl("STATIC", "", SS_LEFT, 24, 14, 540, 28, hwnd, ID_WIZ_HDR_TITLE, inst, bold_font);
        add_ctrl("STATIC", "", SS_LEFT, 34, 44, 530, 22, hwnd, ID_WIZ_HDR_SUB, inst, font);
        add_ctrl("STATIC", "", SS_ETCHEDHORZ, 0, 72, 602, 2, hwnd, ID_WIZ_LINE_TOP, inst, font);

        add_ctrl("STATIC", "", SS_LEFT, 28, 84, 540, 120, hwnd, ID_WIZ_BODY, inst, font);
        add_ctrl("BUTTON", "", BS_OWNERDRAW, 28, 225, 256, 40, hwnd, ID_WIZ_OPT1, inst, font);
        add_ctrl("BUTTON", "", BS_OWNERDRAW, 300, 225, 256, 40, hwnd, ID_WIZ_OPT2, inst, font);

        add_ctrl("STATIC", "", SS_ETCHEDHORZ, 0, 285, 602, 2, hwnd, ID_WIZ_LINE_BOT, inst, font);
        add_ctrl("BUTTON", "< 戻る(B)", BS_OWNERDRAW, 236, 298, 106, 36, hwnd, ID_WIZ_BACK, inst, font);
        add_ctrl("BUTTON", "次へ(N) >", BS_OWNERDRAW, 350, 298, 110, 36, hwnd, ID_WIZ_NEXT, inst, font);
        add_ctrl("BUTTON", "ホームへ", BS_OWNERDRAW, 468, 298, 106, 36, hwnd, ID_WIZ_EXIT, inst, font);
    }
}
