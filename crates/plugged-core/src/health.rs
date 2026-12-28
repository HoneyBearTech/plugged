// SPDX-License-Identifier: AGPL-3.0-or-later

//! Drive health (SPECIFICATION.md F32): what the drive itself, through the
//! system, says about its health. Read only; Plugged never starts a
//! self-test (AGENTS.md §1). Counters the system only gives to
//! administrators are named as such, never asked for with elevation.

use crate::issues::{Issue, IssueKind, Severity};
use crate::model::Device;
use crate::{i18n::tr, msg};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Healthy,
    /// The drive warns (Windows "Warning", a SMART threshold near).
    Warning,
    /// The drive says it's failing (Windows "Unhealthy", SMART "Failing").
    Failing,
    Unknown,
}

impl HealthStatus {
    pub fn label(self) -> &'static str {
        match self {
            HealthStatus::Healthy => tr("healthy"),
            HealthStatus::Warning => tr("warning"),
            HealthStatus::Failing => tr("failing"),
            HealthStatus::Unknown => tr("not-reported"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DriveHealth {
    pub status: HealthStatus,
    /// "SSD", "HDD".
    #[serde(default)]
    pub media: Option<String>,
    #[serde(default)]
    pub temperature_c: Option<i32>,
    /// Percentage of rated endurance used (NVMe "percentage used").
    #[serde(default)]
    pub wear_pct: Option<u8>,
    #[serde(default)]
    pub power_on_hours: Option<u64>,
    /// Why some values are missing: "Temperature and wear need administrator
    /// rights".
    #[serde(default)]
    pub note: Option<String>,
}

pub fn issues(d: &Device) -> Vec<Issue> {
    let Some(h) = &d.health else {
        return Vec::new();
    };
    let mut out = Vec::new();
    match h.status {
        HealthStatus::Failing => out.push(Issue {
            device: d.id.clone(),
            kind: IssueKind::Health,
            severity: Severity::Bad,
            title: msg!("issue-failing", device = &d.name),
            advice: tr("failing-help").into(),
        }),
        HealthStatus::Warning => out.push(Issue {
            device: d.id.clone(),
            kind: IssueKind::Health,
            severity: Severity::Warn,
            title: msg!("issue-health", device = &d.name),
            advice: tr("health-help").into(),
        }),
        _ => {}
    }
    if let Some(w) = h.wear_pct.filter(|w| *w >= 90) {
        out.push(Issue {
            device: d.id.clone(),
            kind: IssueKind::Health,
            severity: Severity::Warn,
            title: msg!("issue-wear", device = &d.name, percent = w),
            advice: tr("worn-help").into(),
        });
    }
    if let Some(t) = h.temperature_c.filter(|t| *t >= 70) {
        out.push(Issue {
            device: d.id.clone(),
            kind: IssueKind::Health,
            severity: Severity::Warn,
            title: msg!("issue-hot", device = &d.name, temperature = t),
            advice: tr("hot-help").into(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Bus, Kind};

    fn drive(h: DriveHealth) -> Device {
        let mut d = Device::new("d", "WD_BLACK SN770", Kind::Storage, Bus::Storage);
        d.health = Some(h);
        d
    }

    #[test]
    fn status_wear_and_heat() {
        let ok = DriveHealth {
            status: HealthStatus::Healthy,
            media: Some("SSD".into()),
            temperature_c: Some(45),
            wear_pct: Some(3),
            power_on_hours: Some(1200),
            note: None,
        };
        assert!(issues(&drive(ok.clone())).is_empty());
        let bad = DriveHealth {
            status: HealthStatus::Failing,
            ..ok.clone()
        };
        assert_eq!(issues(&drive(bad))[0].severity, Severity::Bad);
        let worn = DriveHealth {
            wear_pct: Some(95),
            temperature_c: Some(75),
            ..ok
        };
        assert_eq!(issues(&drive(worn)).len(), 2);
    }
}
