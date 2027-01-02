//! Self-contained localization for `hachimi-freecam`.
//!
//! All 11 locale tables live inside `plugins/hachimi-freecam/assets/locales/*.json`
//! and are embedded directly into the plugin binary so MateChimi itself carries
//! zero free-camera locale keys.

use std::collections::HashMap;
use std::ffi::CString;

use once_cell::sync::Lazy;

use crate::api;

type LocaleMap = HashMap<String, String>;

fn parse_locale(json: &str) -> LocaleMap {
    serde_json::from_str(json).unwrap_or_default()
}

static LOCALES: Lazy<HashMap<&'static str, LocaleMap>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert("en", parse_locale(include_str!("../assets/locales/en.json")));
    map.insert("es", parse_locale(include_str!("../assets/locales/es.json")));
    map.insert("fil", parse_locale(include_str!("../assets/locales/fil.json")));
    map.insert("id", parse_locale(include_str!("../assets/locales/id.json")));
    map.insert("ja", parse_locale(include_str!("../assets/locales/ja.json")));
    map.insert("ko", parse_locale(include_str!("../assets/locales/ko.json")));
    map.insert("pt-br", parse_locale(include_str!("../assets/locales/pt-br.json")));
    map.insert("ru", parse_locale(include_str!("../assets/locales/ru.json")));
    map.insert("vi", parse_locale(include_str!("../assets/locales/vi.json")));
    map.insert("zh-cn", parse_locale(include_str!("../assets/locales/zh-cn.json")));
    map.insert("zh-tw", parse_locale(include_str!("../assets/locales/zh-tw.json")));
    map
});

/// Resolves a plugin locale key using the host's currently active locale,
/// falling back to English and finally to the key itself.
pub fn tr_str(key: &str) -> String {
    let locale = api::current_host_locale();
    let short = locale.split(['-', '_']).next().unwrap_or("en");

    if let Some(table) = LOCALES
        .get(locale.as_str())
        .or_else(|| LOCALES.get(short))
    {
        if let Some(val) = table.get(key) {
            return val.clone();
        }
    }
    if let Some(en) = LOCALES.get("en") {
        if let Some(val) = en.get(key) {
            return val.clone();
        }
    }
    key.to_string()
}

/// Resolves a plugin locale key as a NUL-terminated `CString` for host GUI FFI.
pub fn tr(key: &str) -> CString {
    CString::new(tr_str(key)).unwrap_or_else(|_| CString::new("").unwrap())
}

/// Resolves a plugin locale key and substitutes `%{placeholder}` tokens.
pub fn tr_fmt(key: &str, vars: &[(&str, &str)]) -> String {
    let mut s = tr_str(key);
    for (name, val) in vars {
        s = s.replace(&format!("%{{{name}}}"), val);
    }
    s
}
