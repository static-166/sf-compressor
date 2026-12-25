use std::ffi::CStr;
use std::os::raw::c_char;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sfc_notify_send(title_ptr: *const c_char, body_ptr: *const c_char) {
    if title_ptr.is_null() || body_ptr.is_null() {
        return;
    }
    let title = unsafe { CStr::from_ptr(title_ptr).to_string_lossy() };
    let body = unsafe { CStr::from_ptr(body_ptr).to_string_lossy() };

    let script = format!(
        "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; \
         $template = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); \
         $textNodes = $template.GetElementsByTagName('text'); \
         $textNodes.Item(0).AppendChild($template.CreateTextNode('{}')) > $null; \
         $textNodes.Item(1).AppendChild($template.CreateTextNode('{}')) > $null; \
         $notifier = [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('sf-compressor'); \
         $notifier.Show([Windows.UI.Notifications.ToastNotification]::new($template));",
        escape_xml(&title),
        escape_xml(&body)
    );

    let _ = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x08000000)
        .spawn();
}
