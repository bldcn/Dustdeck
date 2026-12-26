//! Interface language: Korean, English or Simplified Chinese, from deck.json "lang"
//! ("ko" / "en" / "zh"). Without it the system display language decides
//! (Korean -> ko, Chinese -> zh, anything else -> en).

use serde_json::Value;
use std::sync::atomic::{AtomicU8, Ordering};

const UNSET: u8 = 0;
const KO: u8 = 1;
const EN: u8 = 2;
const ZH: u8 = 3;
static LANG: AtomicU8 = AtomicU8::new(UNSET);

#[cfg(windows)]
fn system() -> u8 {
    // primary language ids: 0x12 is Korean, 0x04 is Chinese
    let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    match id & 0x3ff {
        0x12 => KO,
        0x04 => ZH,
        _ => EN,
    }
}

/// macOS: the first of the user's preferred languages ("ko-KR", "en-US", "zh-Hans-CN", ...), asked once.
#[cfg(not(windows))]
fn system() -> u8 {
    static SYSTEM: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *SYSTEM.get_or_init(|| {
        let out = std::process::Command::new("defaults").args(["read", "-g", "AppleLanguages"]).output();
        let text = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
        let first = text.lines().nth(1).unwrap_or("").trim().trim_matches(['"', ',']);
        if first.starts_with("ko") { KO } else if first.starts_with("zh") { ZH } else { EN }
    })
}

/// Called whenever deck.json is (re)loaded.
pub fn set_from(cfg: &Value) {
    let l = match cfg.get("lang").and_then(Value::as_str) {
        Some("ko") => KO,
        Some("en") => EN,
        Some("zh") => ZH,
        _ => system(),
    };
    LANG.store(l, Ordering::Relaxed);
}

fn current() -> u8 {
    let l = LANG.load(Ordering::Relaxed);
    if l == UNSET { system() } else { l }
}

pub fn en() -> bool {
    current() == EN
}

pub fn zh() -> bool {
    current() == ZH
}

pub fn code() -> &'static str {
    match current() {
        ZH => "zh",
        EN => "en",
        _ => "ko",
    }
}

/// crate::tr!("한국어 {x}", "English {x}", "中文 {x}") -> String in the current language.
#[macro_export]
macro_rules! tr {
    ($ko:literal, $en:literal, $zh:literal) => {
        if $crate::i18n::zh() { format!($zh) } else if $crate::i18n::en() { format!($en) } else { format!($ko) }
    };
    ($ko:literal, $en:literal, $zh:literal, $($a:tt)*) => {
        if $crate::i18n::zh() { format!($zh, $($a)*) } else if $crate::i18n::en() { format!($en, $($a)*) } else { format!($ko, $($a)*) }
    };
}
