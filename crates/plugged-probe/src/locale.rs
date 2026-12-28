// SPDX-License-Identifier: AGPL-3.0-or-later

/// Read the user's ordered UI languages, not the location or number format.
pub fn ui_languages() -> Vec<String> {
    #[cfg(target_os = "linux")]
    {
        linux_languages(|key| std::env::var(key).ok())
    }
    #[cfg(not(target_os = "linux"))]
    {
        // Read-only: GetUserPreferredUILanguages (Windows) or CFLocaleCopyPreferredLanguages (macOS).
        sys_locale::get_locales().collect()
    }
}

// LANGUAGE is a preference list. LC_ALL, LC_MESSAGES and LANG are overrides,
// not fallbacks to one another; the C locale disables translation.
#[cfg(any(target_os = "linux", test))]
fn linux_languages(get: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(|key| get(key).filter(|s| !s.is_empty()));
    if let Some(tag) = &locale
        && matches!(tag.split(['.', '@']).next(), Some("C" | "POSIX"))
    {
        return Vec::new();
    }
    if let Some(list) = get("LANGUAGE").filter(|s| !s.is_empty()) {
        return list
            .split(':')
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect();
    }
    locale.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_message_locale_precedence() {
        let languages = |vars: &[(&str, &str)]| {
            linux_languages(|key| vars.iter().find(|v| v.0 == key).map(|v| v.1.to_string()))
        };
        assert_eq!(
            languages(&[("LANGUAGE", "de::fr"), ("LANG", "en_US")]),
            ["de", "fr"]
        );
        assert_eq!(
            languages(&[("LC_ALL", "es"), ("LC_MESSAGES", "fr")]),
            ["es"]
        );
        assert_eq!(
            languages(&[("LC_ALL", ""), ("LC_MESSAGES", "fr"), ("LANG", "de")]),
            ["fr"]
        );
        assert_eq!(languages(&[("LANG", "fr_CA.UTF-8")]), ["fr_CA.UTF-8"]);
        for c in ["C", "C.UTF-8", "POSIX"] {
            assert!(languages(&[("LANGUAGE", "fr"), ("LC_ALL", c)]).is_empty());
        }
        assert!(languages(&[]).is_empty());
    }
}
