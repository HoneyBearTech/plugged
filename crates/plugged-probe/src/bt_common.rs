// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the Bluetooth readers on macOS and Linux share.

use plugged_core::Kind;

/// FNV-1a: a stable id from the device's address, so the address itself
/// never ends up in an id, a log or an export.
pub fn stable_id(addr: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in addr.to_uppercase().bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("bt:{h:016x}")
}

/// What a device is, from the system's word for it ("mouse", "headset";
/// empty when it has none), else from its name.
pub fn kind(minor: &str, name: &str) -> Kind {
    let n = name.to_lowercase();
    let says = |w: &[&str]| w.iter().any(|k| n.contains(k));
    match minor.to_lowercase().as_str() {
        "mouse" | "trackpad" => Kind::Mouse,
        "keyboard" => Kind::Keyboard,
        "gamepad" | "game controller" | "joystick" => Kind::Gamepad,
        "headphones" | "headset" | "handsfree" if says(&["bud", "airpod", "earphone"]) => {
            Kind::Earbuds
        }
        "headphones" | "headset" | "handsfree" => Kind::Headphones,
        "speaker" | "loudspeaker" | "portable audio" | "hifi audio" => Kind::Speaker,
        "microphone" => Kind::Microphone,
        "phone" | "smartphone" | "cellular" => Kind::Phone,
        "pen" | "digitizer" => Kind::Pen,
        _ if says(&["bud", "airpod", "earphone"]) => Kind::Earbuds,
        _ if says(&["headphone", "headset"]) => Kind::Headphones,
        _ if says(&["keyboard"]) => Kind::Keyboard,
        _ if says(&["mouse", "trackpad"]) => Kind::Mouse,
        _ if says(&["speaker", "soundbar"]) => Kind::Speaker,
        _ if says(&["controller", "gamepad"]) => Kind::Gamepad,
        _ if says(&["iphone", "phone"]) => Kind::Phone,
        _ => Kind::Other,
    }
}

/// What to search for: the device's name without its owner ("Sam's
/// AirPods Pro" -> "AirPods Pro"; SPECIFICATION.md F07).
pub fn search_name(name: &str) -> String {
    for sep in ["’s ", "'s "] {
        if let Some((_, rest)) = name.split_once(sep) {
            return rest.trim().to_string();
        }
    }
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_address_same_id() {
        assert_eq!(stable_id("aa:bb"), stable_id("AA:BB"));
        assert_ne!(stable_id("AA:BB"), stable_id("AA:BC"));
    }
}
