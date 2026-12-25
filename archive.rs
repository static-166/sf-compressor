use std::env;
use std::ffi::{c_void, CStr, CString};
use std::fs;
use std::os::raw::c_char;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const NO_WIN: u32 = 0x08000000;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn BeginUpdateResourceW(p_file_name: *const u16, b_delete_existing_resources: i32) -> *mut c_void;
    fn UpdateResourceW(
        h_update: *mut c_void,
        lp_type: *const u16,
        lp_name: *const u16,
        w_language: u16,
        lp_data: *const u8,
        cb: u32,
    ) -> i32;
    fn EndUpdateResourceW(h_update: *mut c_void, f_discard: i32) -> i32;
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn get_engine_file(filename: &str) -> PathBuf {
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p1 = dir.join("engine").join(filename);
            if p1.exists() {
                return p1;
            }
            let p2 = dir.join(filename);
            if p2.exists() {
                return p2;
            }
        }
    }
    PathBuf::from(filename)
}

fn find_sfx_icon() -> Option<PathBuf> {
    for name in ["sfx.ico", "icon.ico"] {
        let p = get_engine_file(name);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn apply_ico_to_exe(exe_path: &str, ico_path: &Path) {
    let Ok(ico) = fs::read(ico_path) else { return };
    if ico.len() < 22 {
        return;
    }

    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    if ico.len() < 6 + count * 16 {
        return;
    }

    let h_upd = unsafe { BeginUpdateResourceW(to_wide(exe_path).as_ptr(), 0) };
    if h_upd.is_null() {
        return;
    }

    let mut grp = Vec::with_capacity(6 + count * 14);
    grp.extend_from_slice(&ico[0..6]);

    for i in 0..count {
        let off = 6 + i * 16;
        let size = u32::from_le_bytes([ico[off + 8], ico[off + 9], ico[off + 10], ico[off + 11]]) as usize;
        let data_off = u32::from_le_bytes([ico[off + 12], ico[off + 13], ico[off + 14], ico[off + 15]]) as usize;
        if data_off + size > ico.len() {
            continue;
        }

        let icon_id = (i + 1) as u16;
        unsafe {
            UpdateResourceW(
                h_upd,
                3 as *const u16,
                icon_id as usize as *const u16,
                0x0409,
                ico[data_off..data_off + size].as_ptr(),
                size as u32,
            );
        }
        grp.extend_from_slice(&ico[off..off + 12]);
        grp.extend_from_slice(&icon_id.to_le_bytes());
    }

    unsafe {
        UpdateResourceW(h_upd, 14 as *const u16, 1 as *const u16, 0x0409, grp.as_ptr(), grp.len() as u32);
        EndUpdateResourceW(h_upd, 0);
    }
}

fn cstr_to_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
}

fn write_out(buf: *mut c_char, len: usize, text: &str) {
    if buf.is_null() || len == 0 {
        return;
    }
    let c = CString::new(text.replace('\0', " ")).unwrap_or_default();
    let bytes = c.as_bytes_with_nul();
    let copy_len = bytes.len().min(len);
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf as *mut u8, copy_len);
        *buf.add(len - 1) = 0;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sfc_is_archive(path_ptr: *const c_char) -> i32 {
    let path = cstr_to_string(path_ptr);
    let p = Path::new(&path);
    if p.is_dir() {
        return 0;
    }
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    match ext.as_str() {
        "7z" | "zip" | "tar" | "gz" | "tgz" | "zst" | "tzst" | "rar" | "xz" | "bz2" => 1,
        "exe" => {
            let status = Command::new(get_engine_file("7z.exe"))
                .args(["l", "-p", "-bd", &path])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(NO_WIN)
                .status();
            match status {
                Ok(s) if s.success() || s.code() == Some(2) => 1,
                _ => 0,
            }
        }
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sfc_needs_password(path_ptr: *const c_char) -> i32 {
    let path = cstr_to_string(path_ptr);
    let status = Command::new(get_engine_file("7z.exe"))
        .args(["t", "-p", "-bd", &path])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(NO_WIN)
        .status();

    match status {
        Ok(s) if !s.success() => 1,
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sfc_compress(
    in_ptr: *const c_char,
    fmt_ptr: *const c_char,
    m_ptr: *const c_char,
    lv_ptr: *const c_char,
    pw_ptr: *const c_char,
    out_buf: *mut c_char,
    out_len: usize,
) -> i32 {
    let input = cstr_to_string(in_ptr);
    let fmt = cstr_to_string(fmt_ptr);
    let method = cstr_to_string(m_ptr);
    let lv_str = cstr_to_string(lv_ptr);
    let pw = cstr_to_string(pw_ptr);

    let is_sfx = fmt == "sfx";
    let ext = if is_sfx { "exe" } else { &fmt };
    let output_path = format!("{}.{}", input, ext);
    if Path::new(&output_path).exists() {
        let _ = fs::remove_file(&output_path);
    }

    let lv: u32 = lv_str.trim().parse().unwrap_or(9);
    let max_lv = match method.as_str() {
        "brotli" => 11,
        "lz4" | "lz5" => 12,
        "lizard" => 19,
        "ppmd" | "bzip2" | "deflate" | "lzma2" => 9,
        _ => 22,
    };
    let safe_lv = lv.clamp(1, max_lv);

    let mut cmd = Command::new(get_engine_file("7z.exe"));
    cmd.arg("a")
        .arg(format!("-mx={}", safe_lv))
        .arg("-bd")
        .arg("-y")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(NO_WIN);

    if fmt == "7z" || is_sfx {
        cmd.arg(format!("-m0={}", method));
    } else if fmt == "zip" {
        cmd.arg(format!("-mm={}", method));
    }

    if is_sfx {
        let sfx = get_engine_file("7z.sfx");
        let custom_sfx = get_engine_file("7z_custom.sfx");

        if sfx.exists() {
            if let Some(ico) = find_sfx_icon() {
                let _ = fs::copy(&sfx, &custom_sfx);
                apply_ico_to_exe(&custom_sfx.to_string_lossy(), &ico);
                cmd.arg(format!("-sfx{}", custom_sfx.display()));
            } else {
                cmd.arg(format!("-sfx{}", sfx.display()));
            }
        } else {
            cmd.arg("-sfx");
        }
    }

    if !pw.is_empty() {
        cmd.arg(format!("-p{}", pw));
        if fmt == "7z" || is_sfx {
            cmd.arg("-mhe=on");
        } else if fmt == "zip" {
            cmd.arg("-mem=AES256");
        }
    }

    cmd.arg(&output_path).arg(&input);

    match cmd.status() {
        Ok(s) if s.success() => {
            write_out(out_buf, out_len, &output_path);
            1
        }
        _ => {
            write_out(
                out_buf,
                out_len,
                "ファイルの作成に失敗しました。設定内容や保存先の空き容量・権限をご確認ください。",
            );
            0
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sfc_extract(
    arc_ptr: *const c_char,
    pw_ptr: *const c_char,
    out_buf: *mut c_char,
    out_len: usize,
) -> i32 {
    let arc = cstr_to_string(arc_ptr);
    let pw = cstr_to_string(pw_ptr);
    let p = Path::new(&arc);
    let parent = p.parent().unwrap_or_else(|| Path::new("."));
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("extracted");
    let mut out_dir = parent.join(stem);
    if out_dir.exists() {
        out_dir = parent.join(format!("{}_extracted", stem));
    }
    let out_str = out_dir.to_string_lossy().into_owned();

    let mut cmd = Command::new(get_engine_file("7z.exe"));
    cmd.arg("x")
        .arg(format!("-o{}", out_str))
        .arg("-bd")
        .arg("-y")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(NO_WIN);

    if !pw.is_empty() {
        cmd.arg(format!("-p{}", pw));
    }

    cmd.arg(&arc);

    match cmd.status() {
        Ok(s) if s.success() => {
            write_out(out_buf, out_len, &out_str);
            1
        }
        _ => {
            write_out(
                out_buf,
                out_len,
                "ファイルの展開に失敗しました。パスワードが正しいか、ファイルが破損していないかご確認ください。",
            );
            0
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sfc_self_check(out_buf: *mut c_char, out_len: usize) -> i32 {
    let mut lines = Vec::new();
    let mut ok = 1;

    if get_engine_file("7z.exe").exists() && get_engine_file("7z.dll").exists() {
        lines.push("● 動作環境 : 正常に利用できます");
    } else {
        lines.push("▲ 動作環境 : 一部のファイルが見つかりません");
        ok = 0;
    }

    if get_engine_file("7z.sfx").exists() {
        lines.push("● 自己解凍作成 : 利用可能");
    } else {
        lines.push("● 自己解凍作成 : 標準形式のみ利用可能");
    }

    lines.push("ファイルやフォルダをここへドラッグ＆ドロップすると自動で処理を開始します。");

    write_out(out_buf, out_len, &lines.join("\n"));
    ok
}
