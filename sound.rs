use std::env;
use std::ffi::c_void;
use std::fs;

#[link(name = "winmm")]
unsafe extern "system" {
    fn PlaySoundW(psz_sound: *const u16, hmod: *mut c_void, fdw_sound: u32) -> i32;
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[unsafe(no_mangle)]
pub extern "C" fn sfc_play_sound(kind: u32) {
    let Ok(exe) = env::current_exe() else { return };
    let Some(dir) = exe.parent() else { return };

    if let Ok(txt) = fs::read_to_string(dir.join("sound.json")) {
        if txt.contains("\"enabled\": false") || txt.contains("\"enabled\":false") {
            return;
        }
    }

    let name = match kind {
        1 => "next.wav",
        2 => "done.wav",
        3 => "error.wav",
        _ => "click.wav",
    };

    let wav_path = dir.join("data").join(name);
    if wav_path.exists() {
        let w = to_wide(&wav_path.to_string_lossy());
        unsafe {
            PlaySoundW(w.as_ptr(), std::ptr::null_mut(), 0x00020000 | 0x0001 | 0x0002);
        }
    }
}
