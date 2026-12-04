//! Interface language (English / Simplified Chinese).
//!
//! Strings are written as pairs at the call site: `tr("Function", "函数")`.
//! The choice is global so that engine messages (parse errors) follow it.

use std::sync::atomic::{AtomicBool, Ordering};

static ZH: AtomicBool = AtomicBool::new(false);

pub fn zh() -> bool {
    ZH.load(Ordering::Relaxed)
}

pub fn set_zh(on: bool) {
    ZH.store(on, Ordering::Relaxed);
}

/// Pick the string for the current language.
pub fn tr<'a>(en: &'a str, zh: &'a str) -> &'a str {
    if self::zh() { zh } else { en }
}

/// Whether the system locale asks for Chinese (used on first start).
pub fn system_prefers_zh() -> bool {
    // An explicit locale wins, but ignore the unhelpful "C"/"POSIX" values
    // that launchers such as Git Bash set on Windows.
    let explicit = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .find(|v| {
            let v = v.trim();
            !v.is_empty() && !v.eq_ignore_ascii_case("c") && !v.eq_ignore_ascii_case("posix") && !v.to_ascii_lowercase().starts_with("c.")
        });
    if let Some(v) = explicit {
        return v.to_ascii_lowercase().starts_with("zh");
    }
    #[cfg(windows)]
    {
        // Explorer does not set LANG, so ask Windows for the display
        // language. The low 10 bits of a LANGID are its primary language and
        // 0x04 is Chinese (both Simplified and Traditional).
        // SAFETY: GetUserDefaultUILanguage has no parameters and no
        // preconditions.
        let langid = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
        return langid & 0x03ff == 0x04;
    }
    #[cfg(not(windows))]
    false
}
