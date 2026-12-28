// SPDX-License-Identifier: AGPL-3.0-or-later

//! Report export (SPECIFICATION.md F51): Markdown, JSON and CSV. Serials and
//! volume labels are never in the model, so they can't leak from here.

use crate::i18n::{label, tr};
use crate::issues::Issue;
use crate::model::Snapshot;

fn speed(s: Option<crate::Speed>) -> String {
    s.map(|s| s.short()).unwrap_or_else(|| "—".into())
}

pub fn markdown(snap: &Snapshot, issues: &[Issue]) -> String {
    let mut out = format!("# {}\n\n", tr("report-title"));
    if !issues.is_empty() {
        out.push_str(&format!("## {}\n\n", tr("issues")));
        for i in issues {
            out.push_str(&format!("- **{}**: {}\n", i.kind.label(), i.title));
        }
        out.push('\n');
    }
    out.push_str(&format!(
        "## {}\n\n| {} | {} | {} | {} | {} |\n|---|---|---|---|---|\n",
        tr("devices"),
        tr("device"),
        tr("kind"),
        tr("bus"),
        tr("running-at"),
        tr("capable-of")
    ));
    for d in snap.visible() {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            d.name.replace('|', "/"),
            label(d.kind.group()),
            label(&d.bus_label),
            speed(d.running),
            speed(d.capable)
        ));
    }
    out
}

pub fn json(snap: &Snapshot, issues: &[Issue]) -> String {
    let v = serde_json::json!({ "devices": snap.visible().collect::<Vec<_>>(), "ports": snap.ports, "board": snap.board, "issues": issues });
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

pub fn csv(snap: &Snapshot) -> String {
    let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut out = String::from("name,kind,bus,running,capable,vendor_id,product_id\n");
    for d in snap.visible() {
        out.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            q(&d.name),
            q(d.kind.group()),
            q(&d.bus_label),
            q(&speed(d.running)),
            q(&speed(d.capable)),
            d.vendor_id.map(|v| format!("{v:04x}")).unwrap_or_default(),
            d.product_id.map(|v| format!("{v:04x}")).unwrap_or_default(),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_markdown_and_machine_readable_keys() {
        let snap = Snapshot {
            memory_slots: Some(4),
            devices: vec![crate::Device::new(
                "d",
                "Disk",
                crate::Kind::Storage,
                crate::Bus::Usb,
            )],
            ..Default::default()
        };
        let md = markdown(&snap, &[]);
        assert!(md.starts_with("# Plugged report\n\n## Devices\n"));
        assert!(md.contains("| Disk | Storage | USB |"));
        assert!(csv(&snap).starts_with("name,kind,bus,running,capable,vendor_id,product_id\n"));
        let data = serde_json::to_value(&snap).unwrap();
        assert!(data.get("memory_slots").is_none());
        assert_eq!(data["devices"][0]["kind"], "storage");
    }
}
