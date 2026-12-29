// SPDX-License-Identifier: AGPL-3.0-or-later

//! Bluetooth devices on Linux, from BlueZ over the system D-Bus: every
//! paired device, connected or not, with its battery where BlueZ has it.
//!
//! Three D-Bus methods and one signal subscription, all reads:
//! `org.freedesktop.DBus.NameHasOwner` (is BlueZ running? asked first, so
//! that reading never starts it), BlueZ's
//! `org.freedesktop.DBus.ObjectManager.GetManagedObjects` (its objects and
//! their properties), and `AddMatch` for BlueZ's own change signals. No
//! method of `org.bluez.Adapter1` or `Device1` is ever called: nothing is
//! scanned for, paired, connected or set.

use crate::bt_common::{kind, stable_id};
use crate::common::search_name;
use plugged_core::{Bus, Device};
use std::collections::HashMap;
use std::time::Duration;
use zbus::blocking::{Connection, MessageIterator, connection};
use zbus::fdo::ManagedObjects;
use zbus::zvariant::{OwnedValue, Value};

const BLUEZ: &str = "org.bluez";
const DEVICE: &str = "org.bluez.Device1";
const BATTERY: &str = "org.bluez.Battery1";

type Props = HashMap<String, OwnedValue>;

fn text(p: &Props, key: &str) -> Option<String> {
    match &**p.get(key)? {
        Value::Str(s) => Some(s.trim().to_string()).filter(|s| !s.is_empty()),
        _ => None,
    }
}

fn flag(p: &Props, key: &str) -> bool {
    p.get(key)
        .is_some_and(|v| matches!(&**v, Value::Bool(true)))
}

/// "usb:v046DpB034d0013" or "bluetooth:v004Cp2014d0001": vendor and product.
fn modalias(s: &str) -> Option<(u16, u16)> {
    let (_, ids) = s.split_once(':')?;
    let hex = |from: usize| u16::from_str_radix(ids.get(from..from + 4)?, 16).ok();
    (ids.starts_with('v') && ids.get(5..6) == Some("p")).then_some(())?;
    Some((hex(1)?, hex(6)?))
}

/// The word `bt_common::kind` knows for BlueZ's icon name, which BlueZ
/// derives from the device's class or appearance.
fn minor_type(icon: &str) -> &str {
    match icon {
        "input-mouse" => "mouse",
        "input-keyboard" => "keyboard",
        "input-gaming" => "gamepad",
        "input-tablet" => "pen",
        "audio-headset" => "headset",
        "audio-headphones" => "headphones",
        "audio-card" => "speaker",
        "audio-input-microphone" => "microphone",
        "phone" => "phone",
        _ => "",
    }
}

fn device(props: &Props, battery: Option<&Props>) -> Option<Device> {
    let connected = flag(props, "Connected");
    // Devices merely seen while scanning are BlueZ objects too.
    if !flag(props, "Paired") && !connected {
        return None;
    }
    let address = text(props, "Address")?;
    // With no name, BlueZ's alias is the address with dashes: not shown.
    let name = text(props, "Alias")
        .filter(|a| !a.replace('-', ":").eq_ignore_ascii_case(&address))
        .unwrap_or_else(|| "Bluetooth".into());
    let icon = text(props, "Icon").unwrap_or_default();
    let mut d = Device::new(
        stable_id(&address),
        name.clone(),
        kind(minor_type(&icon), &name),
        Bus::Bluetooth,
    );
    d.bus_label = "Bluetooth".into();
    d.connected = connected;
    if let Some((vendor, product)) = text(props, "Modalias").as_deref().and_then(modalias) {
        d.vendor_id = Some(vendor);
        d.product_id = Some(product);
        if vendor == 0x004C {
            d.manufacturer = Some("Apple".into());
        }
    }
    d.battery = battery
        .and_then(|b| b.get("Percentage"))
        .and_then(|v| match &**v {
            Value::U8(p) => Some((*p).min(100)),
            _ => None,
        });
    if !icon.is_empty() {
        d.raw.push(("Icon".into(), icon));
    }
    d.search_query = search_name(&name);
    Some(d)
}

/// The paired and connected devices in BlueZ's objects, each with the
/// adapter it belongs to ("hci0").
pub fn parse(objects: &ManagedObjects) -> Vec<(String, Device)> {
    let mut paths: Vec<_> = objects.iter().collect();
    paths.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
    paths
        .into_iter()
        .filter_map(|(path, interfaces)| {
            let get = |name: &str| {
                interfaces
                    .iter()
                    .find(|(i, _)| i.as_str() == name)
                    .map(|(_, p)| p)
            };
            let d = device(get(DEVICE)?, get(BATTERY))?;
            // "/org/bluez/hci0/dev_AA_BB_CC_DD_EE_FF"
            let adapter = path.as_str().split('/').nth(3).unwrap_or_default();
            Some((adapter.to_string(), d))
        })
        .collect()
}

/// BlueZ's devices, or None when it isn't running or can't be asked.
pub fn read() -> Option<Vec<(String, Device)>> {
    let conn = connection::Builder::system()
        .ok()?
        .method_timeout(Duration::from_secs(3))
        .build()
        .ok()?;
    let running: bool = conn
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "NameHasOwner",
            &(BLUEZ,),
        )
        .ok()?
        .body()
        .deserialize()
        .ok()?;
    if !running {
        return None;
    }
    let reply = conn
        .call_method(
            Some(BLUEZ),
            "/",
            Some("org.freedesktop.DBus.ObjectManager"),
            "GetManagedObjects",
            &(),
        )
        .ok()?;
    Some(parse(&reply.body().deserialize::<ManagedObjects>().ok()?))
}

/// Whether a changed property is one Plugged shows. Signal strength and the
/// like change all the time while something is scanning.
fn shown(interface: &str, property: &str) -> bool {
    match interface {
        DEVICE => matches!(property, "Paired" | "Connected" | "Alias" | "Icon"),
        BATTERY => property == "Percentage",
        "org.bluez.Adapter1" => property == "Powered",
        _ => false,
    }
}

fn changes_what_is_shown(msg: &zbus::Message) -> bool {
    let header = msg.header();
    let body = msg.body();
    match header.member().map(|m| m.as_str()) {
        Some("PropertiesChanged") => body
            .deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>()
            .is_ok_and(|(interface, changed, gone)| {
                changed.keys().chain(&gone).any(|p| shown(&interface, p))
            }),
        // A battery appears after its device connects; a removed device is
        // one that was unpaired (or a stranger a scan has forgotten).
        Some("InterfacesAdded") => body
            .deserialize::<(zbus::zvariant::OwnedObjectPath, HashMap<String, Props>)>()
            .is_ok_and(|(_, added)| added.contains_key(BATTERY)),
        Some("InterfacesRemoved") => body
            .deserialize::<(zbus::zvariant::OwnedObjectPath, Vec<String>)>()
            .is_ok_and(|(_, removed)| removed.iter().any(|i| i == DEVICE || i == BATTERY)),
        _ => false,
    }
}

/// Calls `on_change` when BlueZ reports a change the kernel's uevents don't
/// carry (pairing, battery level). Listening only.
pub fn watch(on_change: impl Fn() + Send + 'static) {
    let listen = move || -> zbus::Result<()> {
        let conn = Connection::system()?;
        let rule = zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .sender(BLUEZ)?
            .build();
        for msg in MessageIterator::for_match_rule(rule, &conn, None)? {
            if changes_what_is_shown(&msg?) {
                on_change();
            }
        }
        Ok(())
    };
    // Without D-Bus there is nothing to watch; the uevents still arrive.
    let _ = std::thread::Builder::new()
        .name("plugged-bluez".into())
        .spawn(move || listen().ok());
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugged_core::Kind;
    use zbus::names::OwnedInterfaceName;
    use zbus::zvariant::{OwnedObjectPath, Str};

    fn s(v: &str) -> OwnedValue {
        Str::from(v.to_string()).into()
    }

    fn props(list: Vec<(&str, OwnedValue)>) -> Props {
        list.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
    }

    fn object(
        path: &str,
        interfaces: Vec<(&str, Props)>,
    ) -> (OwnedObjectPath, HashMap<OwnedInterfaceName, Props>) {
        (
            OwnedObjectPath::try_from(path).unwrap(),
            interfaces
                .into_iter()
                .map(|(i, p)| (OwnedInterfaceName::try_from(i).unwrap(), p))
                .collect(),
        )
    }

    // Made up after BlueZ's documented properties.
    fn objects() -> ManagedObjects {
        [
            object(
                "/org/bluez/hci0/dev_11_22_33_44_55_66",
                vec![
                    (
                        DEVICE,
                        props(vec![
                            ("Address", s("11:22:33:44:55:66")),
                            ("Alias", s("MX Master 3S")),
                            ("Icon", s("input-mouse")),
                            ("Modalias", s("usb:v046DpB034d0013")),
                            ("Paired", true.into()),
                            ("Connected", true.into()),
                        ]),
                    ),
                    (BATTERY, props(vec![("Percentage", 85u8.into())])),
                ],
            ),
            object(
                "/org/bluez/hci0/dev_22_33_44_55_66_77",
                vec![(
                    DEVICE,
                    props(vec![
                        ("Address", s("22:33:44:55:66:77")),
                        ("Alias", s("22-33-44-55-66-77")),
                        ("Paired", true.into()),
                        ("Connected", false.into()),
                    ]),
                )],
            ),
            // Seen while scanning.
            object(
                "/org/bluez/hci0/dev_33_44_55_66_77_88",
                vec![(
                    DEVICE,
                    props(vec![
                        ("Address", s("33:44:55:66:77:88")),
                        ("Alias", s("Someone's TV")),
                        ("Paired", false.into()),
                        ("Connected", false.into()),
                    ]),
                )],
            ),
        ]
        .into_iter()
        .collect()
    }

    #[test]
    fn paired_devices() {
        let found = parse(&objects());
        assert_eq!(found.len(), 2);
        let (adapter, mouse) = &found[0];
        assert_eq!(adapter, "hci0");
        assert_eq!((mouse.kind, mouse.battery), (Kind::Mouse, Some(85)));
        assert_eq!(
            (mouse.vendor_id, mouse.product_id),
            (Some(0x046D), Some(0xB034))
        );
        assert!(mouse.connected);
        assert!(!mouse.id.contains("11:22"));
        let unnamed = &found[1].1;
        assert_eq!(unnamed.name, "Bluetooth");
        assert!(!unnamed.connected);
        assert_eq!(unnamed.battery, None);
    }

    /// Recorded from BlueZ 5.85 with a paired iPhone; name and address
    /// replaced, properties Plugged doesn't read left out.
    #[test]
    fn a_real_iphone() {
        let phone = object(
            "/org/bluez/hci0/dev_11_22_33_44_55_66",
            vec![
                (
                    DEVICE,
                    props(vec![
                        ("Address", s("11:22:33:44:55:66")),
                        ("Alias", s("Sam’s iPhone")),
                        ("Class", 0x007a_020c_u32.into()),
                        ("Icon", s("phone")),
                        ("Modalias", s("bluetooth:v004Cp7805d1B40")),
                        ("Paired", true.into()),
                        ("Connected", true.into()),
                    ]),
                ),
                (BATTERY, props(vec![("Percentage", 60u8.into())])),
            ],
        );
        let found = parse(&[phone].into_iter().collect());
        let d = &found[0].1;
        assert_eq!(
            (d.kind, d.battery, d.connected),
            (Kind::Phone, Some(60), true)
        );
        assert_eq!((d.vendor_id, d.product_id), (Some(0x004C), Some(0x7805)));
        assert_eq!(d.manufacturer.as_deref(), Some("Apple"));
        assert_eq!(d.search_query, "iPhone");
    }

    #[test]
    fn vendor_and_product() {
        assert_eq!(
            modalias("bluetooth:v004Cp2014d0001"),
            Some((0x004C, 0x2014))
        );
        assert_eq!(modalias("usb:v046D"), None);
        assert_eq!(modalias("nonsense"), None);
    }

    #[test]
    fn signal_strength_does_not_rescan() {
        let changed = |interface: &str, property: &str| {
            let msg = zbus::Message::signal(
                "/org/bluez/hci0/dev_11_22_33_44_55_66",
                "org.freedesktop.DBus.Properties",
                "PropertiesChanged",
            )
            .unwrap()
            .build(&(
                interface,
                HashMap::from([(property, Value::from(1u8))]),
                Vec::<String>::new(),
            ))
            .unwrap();
            changes_what_is_shown(&msg)
        };
        assert!(changed(BATTERY, "Percentage"));
        assert!(changed(DEVICE, "Connected"));
        assert!(!changed(DEVICE, "RSSI"));
    }
}
