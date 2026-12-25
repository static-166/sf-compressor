use crate::archive;
use crate::notify;
use crate::sound::{self, SoundKind};
use crate::ui::*;
use crate::winapi::*;
use crate::wizard::{self, Mode, STATE};
use crate::wizard_ui::*;
use std::ptr::null_mut;

pub unsafe fn on_command(hwnd: HWND, id: usize) {
    match id {
        ID_BTN_CLOSE => {
            sound::play(SoundKind::Click);
            unsafe { PostQuitMessage(0) };
        }
        ID_BTN_THEME => {
            sound::play(SoundKind::Click);
            crate::theme::toggle_theme();
            unsafe { InvalidateRect(hwnd, null_mut(), 1) };
        }
        ID_CHK_SHOW_PW => unsafe {
            sound::play(SoundKind::Click);
            let chk = GetDlgItem(hwnd, ID_CHK_SHOW_PW as i32);
            let show = SendMessageW(chk, BM_GETCHECK, 0, 0) == 1;
            let edit = GetDlgItem(hwnd, ID_EDIT_PW as i32);
            let ch = if show { 0 } else { 0x25CF };
            SendMessageW(edit, EM_SETPASSWORDCHAR, ch, 0);
            InvalidateRect(edit, null_mut(), 1);
        },
        ID_BTN_COMPRESS => {
            sound::play(SoundKind::Click);
            if let Some(p) = unsafe { wizard::select_file(hwnd, false) } {
                let (fmt, m, l, pw) = unsafe { get_settings(hwnd) };
                unsafe { run_compress(hwnd, &p, &fmt, &m, &l, &pw) };
            }
        }
        ID_BTN_EXTRACT => {
            sound::play(SoundKind::Click);
            if let Some(p) = unsafe { wizard::select_file(hwnd, true) } {
                let (_, _, _, pw) = unsafe { get_settings(hwnd) };
                unsafe { run_extract(hwnd, &p, &pw) };
            }
        }
        ID_BTN_CHECK => {
            sound::play(SoundKind::Click);
            let (ok, report) = archive::self_check();
            sound::play(if ok { SoundKind::Done } else { SoundKind::Error });
            unsafe { set_text(hwnd, ID_STATIC_STATUS, &report) };
            notify::send(if ok { "自己点検: 正常" } else { "自己点検: 要確認" }, &report);
        }
        ID_BTN_WIZARD => {
            sound::play(SoundKind::Next);
            STATE.lock().unwrap().start();
            unsafe { refresh_view(hwnd) };
        }
        ID_WIZ_OPT1 => unsafe {
            sound::play(SoundKind::Click);
            handle_opt1(hwnd);
            refresh_view(hwnd);
        },
        ID_WIZ_OPT2 => unsafe {
            sound::play(SoundKind::Click);
            handle_opt2(hwnd);
            refresh_view(hwnd);
        },
        ID_WIZ_BACK => {
            sound::play(SoundKind::Click);
            let mut st = STATE.lock().unwrap();
            if st.step > 1 {
                st.step -= 1;
            }
            drop(st);
            unsafe { refresh_view(hwnd) };
        }
        ID_WIZ_NEXT => {
            sound::play(SoundKind::Next);
            let step = STATE.lock().unwrap().step;
            if step == 1 || step == 2 || step == 3 {
                STATE.lock().unwrap().step += 1;
                unsafe { refresh_view(hwnd) };
            } else if step == 4 {
                let (fmt, m, l, pw) = unsafe { get_settings(hwnd) };
                let mut st = STATE.lock().unwrap();
                st.format = fmt;
                st.method = m;
                st.level = l;
                st.password = pw;
                st.step = 5;
                drop(st);
                unsafe { refresh_view(hwnd) };
            } else if step == 5 {
                let (mode, target, fmt, method, level, pw) = {
                    let st = STATE.lock().unwrap();
                    (st.mode.clone(), st.target_path.clone(), st.format.clone(), st.method.clone(), st.level.clone(), st.password.clone())
                };
                unsafe {
                    set_text(hwnd, ID_WIZ_BODY, "処理を実行しています。しばらくお待ちください...");
                    set_enabled(hwnd, ID_WIZ_BACK, false);
                    set_enabled(hwnd, ID_WIZ_NEXT, false);
                }
                let res = if mode == Mode::Compress {
                    archive::compress(&target, &fmt, &method, &level, &pw)
                } else {
                    archive::extract(&target, &pw)
                };
                let mut st = STATE.lock().unwrap();
                match res {
                    Ok(out) => {
                        sound::play(SoundKind::Done);
                        st.result_text = format!("処理が正常に完了しました。\n\n出力先:\n{}", out);
                        notify::send("完了 (sf-compressor)", &out);
                    }
                    Err(err) => {
                        sound::play(SoundKind::Error);
                        st.result_text = format!("エラーが発生しました:\n\n{}", err);
                        notify::send("エラー (sf-compressor)", &err);
                    }
                }
                st.step = 6;
                drop(st);
                unsafe { refresh_view(hwnd) };
            } else if step == 6 {
                STATE.lock().unwrap().active = false;
                unsafe {
                    refresh_view(hwnd);
                    let (_, report) = archive::self_check();
                    set_text(hwnd, ID_STATIC_STATUS, &report);
                }
            }
        }
        ID_WIZ_EXIT => {
            sound::play(SoundKind::Click);
            STATE.lock().unwrap().active = false;
            unsafe {
                refresh_view(hwnd);
                let (_, report) = archive::self_check();
                set_text(hwnd, ID_STATIC_STATUS, &report);
            }
        }
        _ => {}
    }
}

pub unsafe fn on_dropfiles(hwnd: HWND, h_drop: HDROP) {
    let count = unsafe { DragQueryFileW(h_drop, 0xFFFFFFFF, null_mut(), 0) };
    let wiz_active = STATE.lock().unwrap().active;

    if wiz_active && count > 0 {
        sound::play(SoundKind::Next);
        let mut buf = [0u16; 1024];
        unsafe { DragQueryFileW(h_drop, 0, buf.as_mut_ptr(), 1024) };
        let path_str = unsafe { from_wide_ptr(buf.as_ptr(), 1024) };
        {
            let mut st = STATE.lock().unwrap();
            st.target_path = path_str;
            st.step = 3;
        }
        unsafe { refresh_view(hwnd) };
    } else {
        sound::play(SoundKind::Click);
        let (fmt, m, l, pw) = unsafe { get_settings(hwnd) };
        for i in 0..count {
            let mut buf = [0u16; 1024];
            unsafe { DragQueryFileW(h_drop, i, buf.as_mut_ptr(), 1024) };
            let path_str = unsafe { from_wide_ptr(buf.as_ptr(), 1024) };
            if archive::is_archive(&path_str) {
                unsafe { run_extract(hwnd, &path_str, &pw) };
            } else {
                unsafe { run_compress(hwnd, &path_str, &fmt, &m, &l, &pw) };
            }
        }
    }
    unsafe { DragFinish(h_drop) };
}
