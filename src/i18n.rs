//! Embedded UTF-8 catalogs. English source strings are stable translation keys.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    #[serde(rename = "auto", other)]
    Auto,
    #[serde(rename = "en")]
    English,
    #[serde(rename = "zh-CN")]
    SimplifiedChinese,
    #[serde(rename = "zh-TW")]
    TraditionalChinese,
    #[serde(rename = "ja")]
    Japanese,
    #[serde(rename = "ko")]
    Korean,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "fr")]
    French,
}

impl Language {
    pub const ALL: [Self; 8] = [
        Self::Auto,
        Self::English,
        Self::SimplifiedChinese,
        Self::TraditionalChinese,
        Self::Japanese,
        Self::Korean,
        Self::German,
        Self::French,
    ];

    pub fn native_name(self) -> &'static str {
        match self {
            Self::Auto => "System default",
            Self::English => "English",
            Self::SimplifiedChinese => "简体中文",
            Self::TraditionalChinese => "繁體中文",
            Self::Japanese => "日本語",
            Self::Korean => "한국어",
            Self::German => "Deutsch",
            Self::French => "Français",
        }
    }

    pub fn from_locale(locale: &str) -> Self {
        let locale = locale.replace('_', "-").to_ascii_lowercase();
        let parts: Vec<_> = locale.split(['-', '.']).collect();
        match parts.first().copied().unwrap_or("") {
            "zh" => {
                if parts.contains(&"hant")
                    || (!parts.contains(&"hans")
                        && parts.iter().any(|part| matches!(*part, "tw" | "hk" | "mo")))
                {
                    Self::TraditionalChinese
                } else {
                    Self::SimplifiedChinese
                }
            }
            "ja" => Self::Japanese,
            "ko" => Self::Korean,
            "de" => Self::German,
            "fr" => Self::French,
            _ => Self::English,
        }
    }

    pub fn resolved(self) -> Self {
        if self == Self::Auto {
            *SYSTEM_LANGUAGE
        } else {
            self
        }
    }

    pub fn font_family(self) -> &'static str {
        match self.resolved() {
            Self::SimplifiedChinese => "Microsoft YaHei UI",
            Self::TraditionalChinese => "Microsoft JhengHei UI",
            Self::Japanese => "Yu Gothic UI",
            Self::Korean => "Malgun Gothic",
            _ => "Segoe UI",
        }
    }
}

static SYSTEM_LANGUAGE: LazyLock<Language> = LazyLock::new(|| {
    #[cfg(windows)]
    {
        let mut buffer = [0u16; 85];
        // SAFETY: the API writes at most buffer.len() UTF-16 units, including NUL.
        let len = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut buffer) };
        if len > 1 {
            return Language::from_locale(&String::from_utf16_lossy(&buffer[..len as usize - 1]));
        }
    }
    Language::English
});

type Catalog = BTreeMap<String, String>;
static CATALOGS: LazyLock<[Catalog; 7]> = LazyLock::new(|| {
    [
        include_str!("../locales/en.json"),
        include_str!("../locales/zh-CN.json"),
        include_str!("../locales/zh-TW.json"),
        include_str!("../locales/ja.json"),
        include_str!("../locales/ko.json"),
        include_str!("../locales/de.json"),
        include_str!("../locales/fr.json"),
    ]
    .map(|json| serde_json::from_str(json).expect("valid embedded translation catalog"))
});

pub fn t(language: Language, key: &'static str) -> &'static str {
    let index = match language.resolved() {
        Language::SimplifiedChinese => 1,
        Language::TraditionalChinese => 2,
        Language::Japanese => 3,
        Language::Korean => 4,
        Language::German => 5,
        Language::French => 6,
        _ => 0,
    };
    CATALOGS[index]
        .get(key)
        .or_else(|| CATALOGS[0].get(key))
        .map(String::as_str)
        .unwrap_or(key)
}

pub fn tray_tooltip(language: Language, icons_visible: bool, taskbar_hidden: bool) -> String {
    t(language, "Polterdesk — Icons: {icons} | Taskbar: {taskbar}")
        .replace(
            "{icons}",
            t(language, if icons_visible { "Visible" } else { "Hidden" }),
        )
        .replace(
            "{taskbar}",
            t(
                language,
                if taskbar_hidden {
                    "Auto-hide"
                } else {
                    "Normal"
                },
            ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogs_have_identical_nonempty_keys_and_placeholders() {
        for catalog in CATALOGS.iter() {
            assert_eq!(
                catalog.keys().collect::<Vec<_>>(),
                CATALOGS[0].keys().collect::<Vec<_>>()
            );
            for (key, value) in catalog {
                assert!(!value.trim().is_empty(), "empty translation: {key}");
                for placeholder in ["{icons}", "{taskbar}"] {
                    assert_eq!(
                        key.matches(placeholder).count(),
                        value.matches(placeholder).count()
                    );
                }
            }
        }
    }

    #[test]
    fn locale_matching_handles_regions_scripts_and_unknown_languages() {
        for (locale, expected) in [
            ("zh-CN", Language::SimplifiedChinese),
            ("zh-SG", Language::SimplifiedChinese),
            ("zh-Hans-HK", Language::SimplifiedChinese),
            ("zh-Hant", Language::TraditionalChinese),
            ("zh_TW.UTF-8", Language::TraditionalChinese),
            ("zh-HK", Language::TraditionalChinese),
            ("zh-MO", Language::TraditionalChinese),
            ("ja-JP", Language::Japanese),
            ("ko-KR", Language::Korean),
            ("de-AT", Language::German),
            ("fr-CA", Language::French),
            ("es-ES", Language::English),
            ("", Language::English),
        ] {
            assert_eq!(Language::from_locale(locale), expected, "{locale}");
        }
    }

    #[test]
    fn tooltips_are_localized_and_fit_windows_buffer() {
        for language in Language::ALL {
            for icons in [true, false] {
                for taskbar in [true, false] {
                    let text = tray_tooltip(language, icons, taskbar);
                    assert!(!text.contains('{'));
                    assert!(text.encode_utf16().count() < 128);
                }
            }
        }
        assert!(tray_tooltip(Language::SimplifiedChinese, false, true).contains("隐藏"));
        assert_eq!(t(Language::French, "unknown key"), "unknown key");
    }
}
