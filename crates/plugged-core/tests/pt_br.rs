// SPDX-License-Identifier: AGPL-3.0-or-later

use plugged_core::{
    Bus, Device, EventKind, Kind, Snapshot, Speed,
    i18n::{MESSAGES, tr},
    issues::{copy_title, issues},
    msg,
};

// A separate process keeps the desktop language out of the English unit tests.
#[test]
fn brazilian_portuguese_on_the_desktop() {
    let system = ["pt_BR.UTF-8".into()];
    assert_eq!(MESSAGES.set_language(None, &system), None);
    assert_eq!(MESSAGES.language(), "pt-BR");
    assert_eq!(tr("language-name"), "Português (Brasil)");
    assert_eq!(tr("scan"), "Verificar");
    assert_eq!(EventKind::Scan.label(), "Verificação");
    for (count, text) in [
        (0, "0 dispositivos"),
        (1, "1 dispositivo"),
        (2, "2 dispositivos"),
    ] {
        assert_eq!(msg!("count-devices", count = count), text);
    }

    let mut drive = Device::new("ssd", "Backup da Júlia", Kind::Storage, Bus::Pcie);
    drive.extra.push(("Model".into(), "Samsung 980 PRO".into()));
    drive.running = Some(Speed::Pcie {
        generation: 3,
        width: 2,
    });
    drive.capable = Some(Speed::Pcie {
        generation: 4,
        width: 4,
    });
    let snap = Snapshot {
        devices: vec![drive],
        ..Default::default()
    };
    let list = issues(&snap, &Default::default(), 0);
    assert_eq!(
        list[0].title,
        "Backup da Júlia opera em PCIe 3.0 x2 em vez de PCIe 4.0 x4"
    );
    assert_eq!(
        copy_title(&list[0], snap.devices.first()),
        "Samsung 980 PRO opera em PCIe 3.0 x2 em vez de PCIe 4.0 x4"
    );

    MESSAGES.set_language(Some("en"), &system);
    assert_eq!(tr("devices"), "Devices");
    MESSAGES.set_language(Some("pt-BR"), &["en-US".into()]);
    assert_eq!(tr("devices"), "Dispositivos");
}
