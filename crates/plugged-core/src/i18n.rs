// SPDX-License-Identifier: AGPL-3.0-or-later

//! Desktop messages (F65). The app defaults to the system's UI languages.
//! The command and MCP keep English regardless of desktop settings.

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use fluent_langneg::{NegotiationStrategy, convert_vec_str_to_langids_lossy, negotiate_languages};
use fluent_syntax::ast::PatternElement;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

const ENGLISH: (&str, &str) = ("en", include_str!("../locales/en.ftl"));
const CATALOGS: &[(&str, &str)] = &[ENGLISH, ("pt-BR", include_str!("../locales/pt-BR.ftl"))];

type Bundle = FluentBundle<FluentResource>;
pub static MESSAGES: LazyLock<Messages> = LazyLock::new(|| Messages::new(CATALOGS));

fn select(preferred: &[String], available: &[&str]) -> String {
    let requested = convert_vec_str_to_langids_lossy(preferred.iter().map(|s| {
        s.split(['.', '@'])
            .next()
            .unwrap_or_default()
            .trim()
            .replace('_', "-")
    }));
    let supported = convert_vec_str_to_langids_lossy(available);
    negotiate_languages(&requested, &supported, None, NegotiationStrategy::Lookup)
        .first()
        .map_or_else(|| ENGLISH.0.to_string(), |id| id.to_string())
}

fn bundle((language, source): (&str, &str)) -> Bundle {
    let mut bundle = Bundle::new_concurrent(convert_vec_str_to_langids_lossy([language]));
    // Keep device names and hardware IDs byte-for-byte in copied messages.
    bundle.set_use_isolating(false);
    let resource = FluentResource::try_new(source.to_string()).unwrap_or_else(|(valid, _)| valid);
    // A broken translation must not prevent startup. Tests reject syntax errors and duplicates.
    let _ = bundle.add_resource(resource);
    bundle
}

// Bundles don't move when the language changes. Existing menus and probe
// threads can finish using labels they borrowed before the switch.
pub struct Messages {
    catalogs: Vec<(&'static str, Bundle)>,
    active: AtomicUsize,
}

impl Messages {
    fn new(catalogs: &[(&'static str, &str)]) -> Self {
        Self {
            catalogs: catalogs.iter().map(|&c| (c.0, bundle(c))).collect(),
            active: AtomicUsize::new(0),
        }
    }

    /// Return the saved preference, or System if it's absent or no longer available.
    pub fn set_language(&self, saved: Option<&str>, system: &[String]) -> Option<&'static str> {
        let tags: Vec<_> = self.catalogs.iter().map(|c| c.0).collect();
        let choice = tags.iter().position(|&tag| Some(tag) == saved);
        let index = choice.unwrap_or_else(|| {
            let selected = select(system, &tags);
            tags.iter().position(|&tag| tag == selected).unwrap_or(0)
        });
        self.active.store(index, Ordering::Relaxed);
        choice.map(|i| tags[i])
    }

    pub fn language(&self) -> &'static str {
        self.catalogs[self.active.load(Ordering::Relaxed)].0
    }

    /// Use each language's own name so it can be found from any other language.
    pub fn languages(&self) -> impl Iterator<Item = (&'static str, &str)> {
        self.catalogs
            .iter()
            .map(|(tag, bundle)| (*tag, plain(bundle, "language-name").unwrap_or(tag)))
    }

    fn bundles(&self) -> impl Iterator<Item = &Bundle> {
        let i = self.active.load(Ordering::Relaxed);
        std::iter::once(&self.catalogs[i].1).chain((i != 0).then_some(&self.catalogs[0].1))
    }

    fn label(&self, id: &str) -> Option<&str> {
        self.bundles().find_map(|bundle| plain(bundle, id))
    }

    fn format(&self, id: &str, args: &FluentArgs) -> String {
        for bundle in self.bundles() {
            if let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) {
                let mut errors = Vec::new();
                let value = bundle.format_pattern(pattern, Some(args), &mut errors);
                if errors.is_empty() {
                    return value.into_owned();
                }
            }
        }
        id.to_string()
    }
}

// Plain labels are borrowed from the catalog, even in a hot render path.
fn plain<'a>(bundle: &'a Bundle, id: &str) -> Option<&'a str> {
    match bundle.get_message(id)?.value()?.elements.as_slice() {
        [PatternElement::TextElement { value }] => Some(*value),
        _ => None,
    }
}

pub fn tr(id: &'static str) -> &'static str {
    MESSAGES.label(id).unwrap_or(id)
}

/// Only translate known metadata at the point of display. Queries,
/// device identities and hardware lookups use the original keys.
pub fn label(key: &str) -> &str {
    match key {
        "System" => tr("system"),
        "Memory" => tr("memory"),
        "Storage" => tr("storage"),
        "Display" => tr("display"),
        "Audio" => tr("audio"),
        "Network" => tr("network"),
        "Other" => tr("other"),
        "Input" => tr("input"),
        "Video capture" => tr("video-capture"),
        "Unknown" => tr("unknown"),
        "Hardware ID" => tr("hardware-id"),
        "Model" => tr("model"),
        "Part number" => tr("part-number"),
        "Size" => tr("size"),
        "Type" => tr("type"),
        "Bank" => tr("bank"),
        "Slot" => tr("slot"),
        "Socket" => tr("socket"),
        "Cores" => tr("cores"),
        "Performance cores" => tr("performance-cores"),
        "Efficiency cores" => tr("efficiency-cores"),
        "Threads" => tr("threads"),
        "Base clock" => tr("base-clock"),
        "Max clock" => tr("max-clock"),
        "Clock speed" => tr("clock-speed"),
        "L1 cache" => tr("cache-l1"),
        "L2 cache" => tr("cache-l2"),
        "L3 cache" => tr("cache-l3"),
        "Firmware" => tr("firmware"),
        "Version" => tr("version-label"),
        "Release date" => tr("release-date"),
        "Revision" => tr("revision"),
        "Chipset" => tr("chipset"),
        "Chipset link" => tr("chipset-link"),
        "Expansion slots" => tr("expansion-slots"),
        "Mode" => tr("mode"),
        "Modules" => tr("modules"),
        "Internal link" => tr("internal-link"),
        "Slot link" => tr("slot-link"),
        "Built in" => tr("built-in-label"),
        "Left battery" => tr("left-battery"),
        "Right battery" => tr("right-battery"),
        "Case battery" => tr("case-battery"),
        "Computer" => tr("computer"),
        "Phone" => tr("phone"),
        "Network access point" => tr("access-point"),
        "Headset" => tr("headset"),
        "Speaker" => tr("speaker"),
        "Headphones" => tr("headphones"),
        "Car audio" => tr("car-audio"),
        "Portable audio" => tr("portable-audio"),
        "Video device" => tr("video-device"),
        "Audio device" => tr("audio-device"),
        "Keyboard" => tr("keyboard"),
        "Mouse" => tr("mouse"),
        "Keyboard and mouse" => tr("keyboard-mouse"),
        "Game controller" => tr("game-controller"),
        "Drawing tablet" => tr("tablet"),
        "Remote control" => tr("remote-control"),
        "Input device" => tr("input-device"),
        "Printer or camera" => tr("printer-camera"),
        "Wearable" => tr("wearable"),
        "Toy" => tr("toy"),
        "Health device" => tr("health-device"),
        "Instance ID" => tr("instance-id"),
        "Class" => tr("class"),
        "Enumerator" => tr("enumerator"),
        "Service" => tr("service"),
        "Location" => tr("location"),
        "PCIe link" => tr("pcie-link"),
        "Interfaces" => tr("interfaces"),
        "Bluetooth Classic" => tr("bluetooth-classic"),
        _ => key,
    }
}

pub fn message<'a>(
    id: &str,
    values: impl IntoIterator<Item = (&'a str, FluentValue<'a>)>,
) -> String {
    MESSAGES.format(id, &values.into_iter().collect())
}

/// A full message with named arguments. Pass counts as numbers for Fluent plurals.
#[macro_export]
macro_rules! msg {
    ($id:literal, $($key:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::message($id, [$( (stringify!($key), ($value).into()) ),+])
    };
}

#[cfg(test)]
mod catalogs;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_display_language_has_priority_over_the_second_choice() {
        let languages: Vec<String> = serde_json::from_str(include_str!(
            "../../../tests/fixtures/windows/ui-languages.json"
        ))
        .unwrap();
        assert_eq!(select(&languages, &["pt-BR", "en"]), "en");
    }

    #[test]
    fn language_order_regions_and_fallback() {
        let choose = |tags: &[&str]| {
            select(
                &tags.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                &["en", "fr", "fr-CA"],
            )
        };
        assert_eq!(choose(&["de", "FR_ca.UTF-8@latin", "en-US"]), "fr-CA");
        assert_eq!(choose(&["fr-FR", "en"]), "fr");
        assert_eq!(choose(&["en-GB", "fr-CA"]), "en");
        assert_eq!(choose(&["!", "fr"]), "fr");
        assert_eq!(choose(&["C", "ja"]), "en");
        assert_eq!(choose(&[]), "en");
    }

    #[test]
    fn switching_keeps_borrowed_labels_and_respects_explicit_choice() {
        let messages = Messages::new(&[
            ("en", "language-name = English\nok = Yes"),
            ("fr", "language-name = Français\nok = Oui"),
        ]);
        let system = ["fr-FR".into()];
        assert_eq!(
            messages.languages().collect::<Vec<_>>(),
            [("en", "English"), ("fr", "Français")]
        );
        assert_eq!(messages.set_language(Some("en"), &system), Some("en"));
        let label = messages.label("ok");
        assert_eq!(messages.set_language(None, &system), None);
        assert_eq!(messages.language(), "fr");
        assert_eq!(messages.label("ok"), Some("Oui"));
        assert_eq!(label, Some("Yes"));
        assert_eq!(messages.set_language(Some("unknown"), &[]), None);
        assert_eq!(messages.language(), "en");
    }

    #[test]
    fn incomplete_catalog_falls_back_per_message_and_preserves_input() {
        let messages = Messages::new(&[
            ("en", "ok = Yes\nno = No\nbroken = Hi { $name }"),
            ("fr", "ok = Oui\nbroken = { $missing }"),
        ]);
        messages.set_language(Some("fr"), &[]);
        let mut args = FluentArgs::new();
        args.set("name", "José { $name }");
        assert_eq!(messages.label("ok"), Some("Oui"));
        assert_eq!(messages.label("no"), Some("No"));
        assert_eq!(messages.format("broken", &args), "Hi José { $name }");
        assert_eq!(messages.format("unknown", &args), "unknown");
    }
}
