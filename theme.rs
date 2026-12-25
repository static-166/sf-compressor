use crate::ui::*;
use crate::winapi::*;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq)]
pub enum CudTheme {
    LightCud,
    DarkCud,
    SkyCud,
    ForestCud,
    AmberCud,
    Custom(u8, u8, u8),
}

pub static CURRENT_THEME: Mutex<CudTheme> = Mutex::new(CudTheme::LightCud);

fn config_path() -> PathBuf {
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("theme.ini");
        }
    }
    PathBuf::from("theme.ini")
}

fn time_based_theme() -> CudTheme {
    let mut st: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut st) };
    if st.w_hour >= 6 && st.w_hour < 18 {
        CudTheme::LightCud
    } else {
        CudTheme::DarkCud
    }
}

fn parse_hex_color(s: &str) -> Option<(u8, u8, u8)> {
    let pos = s.find('#')?;
    let hex = s.get(pos + 1..pos + 7)?;
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some((r, g, b))
}

pub fn init_theme() {
    let path = config_path();
    let chosen = if let Ok(text) = fs::read_to_string(&path) {
        let val = text.trim().to_lowercase();
        if let Some((r, g, b)) = parse_hex_color(&val) {
            CudTheme::Custom(r, g, b)
        } else if val.contains("dark") {
            CudTheme::DarkCud
        } else if val.contains("sky") || val.contains("blue") {
            CudTheme::SkyCud
        } else if val.contains("forest") || val.contains("green") {
            CudTheme::ForestCud
        } else if val.contains("amber") || val.contains("yellow") {
            CudTheme::AmberCud
        } else if val.contains("light") {
            CudTheme::LightCud
        } else {
            time_based_theme()
        }
    } else {
        time_based_theme()
    };
    *CURRENT_THEME.lock().unwrap() = chosen;
}

pub fn toggle_theme() {
    let mut t = CURRENT_THEME.lock().unwrap();
    let (next, name) = match *t {
        CudTheme::LightCud => (CudTheme::DarkCud, "dark".to_string()),
        CudTheme::DarkCud => (CudTheme::SkyCud, "sky".to_string()),
        CudTheme::SkyCud => (CudTheme::ForestCud, "forest".to_string()),
        CudTheme::ForestCud => (CudTheme::AmberCud, "amber".to_string()),
        CudTheme::AmberCud => (CudTheme::LightCud, "light".to_string()),
        CudTheme::Custom(_, _, _) => (CudTheme::LightCud, "light".to_string()),
    };
    *t = next;
    let _ = fs::write(config_path(), format!("theme={}\n", name));
}

pub fn bg_color() -> COLORREF {
    match *CURRENT_THEME.lock().unwrap() {
        CudTheme::LightCud => rgb(245, 248, 252),
        CudTheme::DarkCud => rgb(28, 32, 38),
        CudTheme::SkyCud => rgb(232, 244, 255),
        CudTheme::ForestCud => rgb(235, 248, 242),
        CudTheme::AmberCud => rgb(255, 250, 232),
        CudTheme::Custom(r, g, b) => rgb(r, g, b),
    }
}

fn is_dark_bg() -> bool {
    match *CURRENT_THEME.lock().unwrap() {
        CudTheme::DarkCud => true,
        CudTheme::Custom(r, g, b) => {
            let luma = (r as u32) * 299 + (g as u32) * 587 + (b as u32) * 114;
            luma < 128_000
        }
        _ => false,
    }
}

pub fn text_color() -> COLORREF {
    if is_dark_bg() {
        rgb(240, 244, 248)
    } else {
        rgb(20, 28, 40)
    }
}

pub fn card_colors(ctl_id: usize) -> (COLORREF, COLORREF, COLORREF) {
    let dark = is_dark_bg();
    match ctl_id {
        ID_BTN_CLOSE => (rgb(255, 75, 0), rgb(255, 255, 255), rgb(200, 50, 0)),
        ID_BTN_COMPRESS => (rgb(0, 90, 255), rgb(255, 255, 255), rgb(0, 60, 190)),
        ID_BTN_EXTRACT => (rgb(3, 175, 122), rgb(255, 255, 255), rgb(2, 130, 90)),
        ID_BTN_WIZARD => (rgb(246, 170, 0), rgb(20, 24, 30), rgb(200, 130, 0)),
        ID_BTN_CHECK => (rgb(77, 196, 255), rgb(15, 24, 36), rgb(30, 150, 210)),
        ID_BTN_THEME => {
            if dark {
                (rgb(255, 241, 0), rgb(20, 20, 20), rgb(200, 185, 0))
            } else {
                (rgb(55, 65, 81), rgb(255, 255, 255), rgb(30, 36, 46))
            }
        }
        _ => {
            if dark {
                (rgb(52, 60, 72), rgb(240, 244, 248), rgb(110, 125, 145))
            } else {
                (rgb(228, 236, 246), rgb(20, 28, 40), rgb(140, 158, 180))
            }
        }
    }
}

pub unsafe fn erase_window_bg(hwnd: HWND, hdc: HDC) {
    let mut rc: RECT = unsafe { std::mem::zeroed() };
    unsafe {
        GetClientRect(hwnd, &mut rc);
        let hbr = CreateSolidBrush(bg_color());
        FillRect(hdc, &rc, hbr);
    }
}

pub unsafe fn draw_owner_button(dis: &DRAWITEMSTRUCT) {
    let id = dis.ctl_id as usize;
    let (mut fill, fg, border) = card_colors(id);
    let pressed = (dis.item_state & 1) != 0;
    if pressed {
        fill = border;
    }

    let mut rc = RECT {
        left: dis.rc_item.left,
        top: dis.rc_item.top,
        right: dis.rc_item.right,
        bottom: dis.rc_item.bottom,
    };

    unsafe {
        let hbr_fill = CreateSolidBrush(fill);
        let hbr_border = CreateSolidBrush(border);
        FillRect(dis.h_dc, &rc, hbr_fill);
        FrameRect(dis.h_dc, &rc, hbr_border);

        let mut buf = [0u16; 128];
        let len = GetWindowTextW(dis.hwnd_item, buf.as_mut_ptr(), 128);
        SetBkMode(dis.h_dc, TRANSPARENT);
        SetTextColor(dis.h_dc, fg);
        DrawTextW(dis.h_dc, buf.as_ptr(), len, &mut rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }
}
