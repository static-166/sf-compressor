use crate::winapi::*;
use crate::wizard::{self, Mode, STATE};

pub const ID_WIZ_HDR_TITLE: usize = 200;
pub const ID_WIZ_HDR_SUB: usize = 201;
pub const ID_WIZ_LINE_TOP: usize = 202;
pub const ID_WIZ_BODY: usize = 203;
pub const ID_WIZ_OPT1: usize = 204;
pub const ID_WIZ_OPT2: usize = 205;
pub const ID_WIZ_LINE_BOT: usize = 206;
pub const ID_WIZ_BACK: usize = 207;
pub const ID_WIZ_NEXT: usize = 208;
pub const ID_WIZ_EXIT: usize = 209;

pub unsafe fn set_text(hwnd: HWND, id: usize, text: &str) {
    let h = unsafe { GetDlgItem(hwnd, id as i32) };
    let w = to_wide(text);
    unsafe { SetWindowTextW(h, w.as_ptr()) };
}

pub unsafe fn set_visible(hwnd: HWND, id: usize, show: bool) {
    let h = unsafe { GetDlgItem(hwnd, id as i32) };
    let cmd = if show { SW_SHOW } else { SW_HIDE };
    unsafe { ShowWindow(h, cmd) };
}

pub unsafe fn set_enabled(hwnd: HWND, id: usize, enable: bool) {
    let h = unsafe { GetDlgItem(hwnd, id as i32) };
    let val = if enable { 1 } else { 0 };
    unsafe { EnableWindow(h, val) };
}

pub unsafe fn update_wizard_view(hwnd: HWND, opt_ids: &[usize; 9]) {
    let st = STATE.lock().unwrap();
    for id in [ID_WIZ_HDR_TITLE, ID_WIZ_HDR_SUB, ID_WIZ_LINE_TOP, ID_WIZ_BODY, ID_WIZ_LINE_BOT, ID_WIZ_BACK, ID_WIZ_NEXT, ID_WIZ_EXIT] {
        unsafe { set_visible(hwnd, id, true) };
    }

    match st.step {
        1 => unsafe {
            set_text(hwnd, ID_WIZ_HDR_TITLE, "sf-compressor ウィザードへようこそ");
            set_text(hwnd, ID_WIZ_HDR_SUB, "手順に沿ってファイルの作成・展開を行います。");
            set_text(
                hwnd,
                ID_WIZ_BODY,
                "このウィザードでは、高圧縮アーカイブやパスワード付き書庫、自己解凍ファイルの作成・展開を順番に設定できます。\n\n続行するには [次へ(N) >] をクリックしてください。",
            );
            set_visible(hwnd, ID_WIZ_OPT1, false);
            set_visible(hwnd, ID_WIZ_OPT2, false);
            for &id in opt_ids {
                set_visible(hwnd, id, false);
            }
            set_enabled(hwnd, ID_WIZ_BACK, false);
            set_enabled(hwnd, ID_WIZ_NEXT, true);
            set_text(hwnd, ID_WIZ_NEXT, "次へ(N) >");
            set_text(hwnd, ID_WIZ_EXIT, "キャンセル");
        },
        2 => unsafe {
            set_text(hwnd, ID_WIZ_HDR_TITLE, "作業内容の選択");
            set_text(hwnd, ID_WIZ_HDR_SUB, "実行したい操作を選択してください。");
            let current = if st.mode == Mode::Compress {
                "現在の選択: 【ファイル・フォルダを圧縮する】"
            } else {
                "現在の選択: 【圧縮ファイルを展開（解凍）する】"
            };
            set_text(hwnd, ID_WIZ_BODY, &format!("下のボタンから操作を選び、[次へ(N) >] を押してください。\n\n{}", current));
            set_text(hwnd, ID_WIZ_OPT1, "ファイル・フォルダを圧縮する");
            set_text(hwnd, ID_WIZ_OPT2, "圧縮ファイルを解凍する");
            set_visible(hwnd, ID_WIZ_OPT1, true);
            set_visible(hwnd, ID_WIZ_OPT2, true);
            for &id in opt_ids {
                set_visible(hwnd, id, false);
            }
            set_enabled(hwnd, ID_WIZ_BACK, true);
            set_enabled(hwnd, ID_WIZ_NEXT, true);
            set_text(hwnd, ID_WIZ_NEXT, "次へ(N) >");
        },
        3 => unsafe {
            set_text(hwnd, ID_WIZ_HDR_TITLE, "対象ファイル・フォルダの選択");
            set_text(hwnd, ID_WIZ_HDR_SUB, "参照ボタンまたはドラッグ＆ドロップで対象を指定します。");
            let path_disp = if st.target_path.is_empty() { "（未選択）" } else { &st.target_path };
            set_text(hwnd, ID_WIZ_BODY, &format!("選択中の対象:\n{}", path_disp));
            set_text(hwnd, ID_WIZ_OPT1, "ファイルを選択...");
            if st.mode == Mode::Compress {
                set_text(hwnd, ID_WIZ_OPT2, "フォルダを選択...");
                set_visible(hwnd, ID_WIZ_OPT2, true);
            } else {
                set_visible(hwnd, ID_WIZ_OPT2, false);
            }
            set_visible(hwnd, ID_WIZ_OPT1, true);
            for &id in opt_ids {
                set_visible(hwnd, id, false);
            }
            set_enabled(hwnd, ID_WIZ_BACK, true);
            set_enabled(hwnd, ID_WIZ_NEXT, !st.target_path.is_empty());
            set_text(hwnd, ID_WIZ_NEXT, "次へ(N) >");
        },
        4 => unsafe {
            set_text(hwnd, ID_WIZ_HDR_TITLE, "形式・パスワードの設定");
            if st.mode == Mode::Compress {
                set_text(hwnd, ID_WIZ_HDR_SUB, "保存形式・圧縮率・パスワードを設定します。");
                set_text(hwnd, ID_WIZ_BODY, "設定を確認して [次へ(N) >] をクリックしてください（パスワードは空欄可）:");
                for &id in opt_ids {
                    set_visible(hwnd, id, true);
                }
            } else {
                set_text(hwnd, ID_WIZ_HDR_SUB, "パスワードが設定されている場合は入力します。");
                set_text(hwnd, ID_WIZ_BODY, "パスワードがない場合は空欄のまま [次へ(N) >] を押してください:");
                for (i, &id) in opt_ids.iter().enumerate() {
                    set_visible(hwnd, id, i >= 6);
                }
            }
            set_visible(hwnd, ID_WIZ_OPT1, false);
            set_visible(hwnd, ID_WIZ_OPT2, false);
            set_enabled(hwnd, ID_WIZ_BACK, true);
            set_enabled(hwnd, ID_WIZ_NEXT, true);
            set_text(hwnd, ID_WIZ_NEXT, "次へ(N) >");
        },
        5 => unsafe {
            set_text(hwnd, ID_WIZ_HDR_TITLE, "設定内容の確認");
            set_text(hwnd, ID_WIZ_HDR_SUB, "内容を確認して処理を開始してください。");
            set_text(hwnd, ID_WIZ_BODY, &st.summary());
            set_visible(hwnd, ID_WIZ_OPT1, false);
            set_visible(hwnd, ID_WIZ_OPT2, false);
            for &id in opt_ids {
                set_visible(hwnd, id, false);
            }
            set_enabled(hwnd, ID_WIZ_BACK, true);
            set_enabled(hwnd, ID_WIZ_NEXT, true);
            set_text(hwnd, ID_WIZ_NEXT, if st.mode == Mode::Compress { "作成(C)" } else { "展開(E)" });
        },
        6 => unsafe {
            set_text(hwnd, ID_WIZ_HDR_TITLE, "処理の完了");
            set_text(hwnd, ID_WIZ_HDR_SUB, "すべての処理が完了しました。");
            set_text(hwnd, ID_WIZ_BODY, &st.result_text);
            set_visible(hwnd, ID_WIZ_OPT1, false);
            set_visible(hwnd, ID_WIZ_OPT2, false);
            for &id in opt_ids {
                set_visible(hwnd, id, false);
            }
            set_enabled(hwnd, ID_WIZ_BACK, false);
            set_enabled(hwnd, ID_WIZ_NEXT, true);
            set_text(hwnd, ID_WIZ_NEXT, "完了(F)");
            set_text(hwnd, ID_WIZ_EXIT, "ホームへ");
        },
        _ => {}
    }
}

pub unsafe fn handle_opt1(hwnd: HWND) {
    let step = STATE.lock().unwrap().step;
    if step == 2 {
        STATE.lock().unwrap().mode = Mode::Compress;
    } else if step == 3 {
        let is_ext = STATE.lock().unwrap().mode == Mode::Extract;
        if let Some(p) = unsafe { wizard::select_file(hwnd, is_ext) } {
            STATE.lock().unwrap().target_path = p;
        }
    }
}

pub unsafe fn handle_opt2(hwnd: HWND) {
    let step = STATE.lock().unwrap().step;
    if step == 2 {
        STATE.lock().unwrap().mode = Mode::Extract;
    } else if step == 3 {
        if let Some(p) = unsafe { wizard::select_folder(hwnd) } {
            STATE.lock().unwrap().target_path = p;
        }
    }
}
