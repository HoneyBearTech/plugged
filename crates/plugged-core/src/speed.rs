// SPDX-License-Identifier: AGPL-3.0-or-later

//! Link speeds: what a device runs at, and what it (or its port) can do.

use crate::{i18n::tr, msg};
use serde::{Deserialize, Serialize};
use std::fmt;

/// A link speed, in the units the bus itself uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "bus", rename_all = "snake_case")]
pub enum Speed {
    /// USB signalling rate in megabits per second (1.5 is stored as 1).
    Usb { mbps: u32 },
    /// PCI Express generation (1 = 2.5 GT/s … 5 = 32 GT/s) and lane count.
    Pcie { generation: u8, width: u8 },
    /// SATA generation: 1 = 1.5, 2 = 3, 3 = 6 Gb/s.
    Sata { generation: u8 },
    /// Memory transfer rate in MT/s (DDR: twice the memory clock).
    Ram { mts: u32 },
    /// A display's refresh rate in hertz, at its current resolution.
    Refresh { hz: u32 },
}

/// Lanes a graphics card's board really connects, for cards whose chip says
/// it can do more. An RTX 5060 Ti reports a maximum of x16 but only has eight
/// lanes wired, so x8 is its full speed (issue #8). A healthy x8 card and an
/// x16 card stuck at x8 report the same thing, so this has to be a list: only
/// models whose published specification says x8.
fn wired_lanes(vendor: u16, device: u16) -> Option<u8> {
    const NVIDIA: u16 = 0x10DE;
    match (vendor, device) {
        // RTX 3050 8 GB and 6 GB, then the laptop RTX 3050.
        (NVIDIA, 0x2507 | 0x2582 | 0x2584) => Some(8),
        (NVIDIA, 0x25A2 | 0x25A5 | 0x25AB | 0x25AC | 0x25E2 | 0x25E5 | 0x25EC) => Some(8),
        // RTX 4060 Ti, RTX 4060, then the laptop RTX 4060.
        (NVIDIA, 0x2803 | 0x2805 | 0x2808 | 0x2882 | 0x28A0 | 0x28E0) => Some(8),
        // RTX 5060 Ti, 5060 and 5050, then the laptop RTX 5070.
        (NVIDIA, 0x2D04 | 0x2D05 | 0x2D83 | 0x2D18 | 0x2D58) => Some(8),
        _ => None,
    }
}

impl Speed {
    /// A PCIe card's reported maximum, cut to the lanes its board connects
    /// where that's known to be fewer. Never below what it runs at now.
    pub fn as_wired(
        self,
        vendor: Option<u16>,
        device: Option<u16>,
        running: Option<Speed>,
    ) -> Speed {
        let (Speed::Pcie { generation, width }, Some(v), Some(d)) = (self, vendor, device) else {
            return self;
        };
        let now = match running {
            Some(Speed::Pcie { width, .. }) => width,
            _ => 0,
        };
        match wired_lanes(v, d) {
            Some(lanes) => Speed::Pcie {
                generation,
                width: width.min(lanes.max(now)),
            },
            None => self,
        }
    }

    pub const USB_LOW: Speed = Speed::Usb { mbps: 1 };
    pub const USB_FULL: Speed = Speed::Usb { mbps: 12 };
    pub const USB_HIGH: Speed = Speed::Usb { mbps: 480 };
    pub const USB_5G: Speed = Speed::Usb { mbps: 5_000 };
    pub const USB_10G: Speed = Speed::Usb { mbps: 10_000 };
    pub const USB_20G: Speed = Speed::Usb { mbps: 20_000 };

    /// Usable bandwidth in megabits per second, for comparing two speeds of
    /// the same bus. PCIe counts every lane after line coding.
    pub fn mbps(self) -> u64 {
        match self {
            Speed::Usb { mbps } => u64::from(mbps),
            Speed::Pcie { generation, width } => {
                // Per lane, after 8b/10b (gen 1–2) or 128b/130b (gen 3+).
                let per_lane = match generation {
                    1 => 2_000,
                    2 => 4_000,
                    3 => 7_877,
                    4 => 15_754,
                    5 => 31_508,
                    6 => 63_015,
                    _ => 0,
                };
                per_lane * u64::from(width)
            }
            Speed::Sata { generation } => match generation {
                1 => 1_500,
                2 => 3_000,
                3 => 6_000,
                _ => 0,
            },
            // One 64-bit channel.
            Speed::Ram { mts } => u64::from(mts) * 64,
            // Not a bandwidth: only ever compared with another refresh rate.
            Speed::Refresh { hz } => u64::from(hz),
        }
    }

    /// Short label for tables and cards: "5 Gbps", "PCIe 4.0 x16", "6 Gb/s".
    pub fn short(self) -> String {
        match self {
            Speed::Usb { mbps: 1 } => "1.5 Mbps".into(),
            Speed::Usb { mbps } if mbps >= 1_000 => format!("{} Gbps", mbps / 1_000),
            Speed::Usb { mbps } => format!("{mbps} Mbps"),
            Speed::Pcie { generation, width } => {
                format!("PCIe {}.0 x{width}", generation.min(9))
            }
            Speed::Sata { generation } => match generation {
                1 => "1.5 Gb/s".into(),
                2 => "3 Gb/s".into(),
                _ => "6 Gb/s".into(),
            },
            Speed::Ram { mts } => format!("{mts} MT/s"),
            Speed::Refresh { hz } => format!("{hz} Hz"),
        }
    }

    /// The standard's own name: "USB 3.2 Gen 1", "USB 2.0 · High Speed".
    pub fn standard(self) -> String {
        match self {
            Speed::Usb { mbps } => match mbps {
                0..=1 => tr("usb-low").into(),
                2..=12 => tr("usb-full").into(),
                13..=480 => tr("usb-high").into(),
                481..=5_000 => "USB 3.2 Gen 1".into(),
                5_001..=10_000 => "USB 3.2 Gen 2".into(),
                10_001..=20_000 => "USB 3.2 Gen 2x2".into(),
                _ => "USB4".into(),
            },
            Speed::Pcie { generation, .. } => {
                let gts = match generation {
                    1 => "2.5",
                    2 => "5",
                    3 => "8",
                    4 => "16",
                    5 => "32",
                    _ => "64",
                };
                msg!("transfer-rate", speed = gts)
            }
            Speed::Ram { mts } => msg!("memory-clock", clock = mts / 2),
            Speed::Refresh { hz } => msg!("refresh-rate", count = hz),
            Speed::Sata { generation } => format!(
                "SATA {}",
                ["I", "II", "III"][usize::from(generation.clamp(1, 3) - 1)]
            ),
        }
    }
}

impl fmt::Display for Speed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.short())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_wired_for_fewer_lanes_than_their_chip() {
        use crate::{Bus, Device, Kind};
        let pcie = |generation, width| Speed::Pcie { generation, width };
        let slow = |id, running: Speed| {
            let mut d = Device::new("gpu", "GPU", Kind::Graphics, Bus::Pcie);
            d.idles_down = true;
            d.running = Some(running);
            d.capable = Some(pcie(5, 16).as_wired(Some(0x10DE), Some(id), d.running));
            d.is_slow()
        };
        // RTX 5060 Ti (issue #8): x8 is all it has, idling or not.
        assert!(!slow(0x2D04, pcie(5, 8)));
        assert!(!slow(0x2D04, pcie(1, 8)));
        // Fewer than its eight lanes is a real limit.
        assert!(slow(0x2D04, pcie(5, 4)));
        // An RTX 4090 at x8 still is one too.
        assert!(slow(0x2684, pcie(4, 8)));
        // The generation stays; a wider link than listed is believed.
        let max = pcie(5, 16);
        assert_eq!(max.as_wired(Some(0x10DE), Some(0x2D04), None), pcie(5, 8));
        assert_eq!(
            max.as_wired(Some(0x10DE), Some(0x2D04), Some(pcie(5, 16))),
            max
        );
        // Another maker's device with the same number is left alone.
        assert_eq!(max.as_wired(Some(0x1002), Some(0x2D04), None), max);
    }

    #[test]
    fn labels() {
        assert_eq!(Speed::USB_LOW.short(), "1.5 Mbps");
        assert_eq!(Speed::USB_HIGH.short(), "480 Mbps");
        assert_eq!(Speed::USB_10G.short(), "10 Gbps");
        assert_eq!(
            Speed::Pcie {
                generation: 4,
                width: 16
            }
            .short(),
            "PCIe 4.0 x16"
        );
        assert_eq!(Speed::USB_5G.standard(), "USB 3.2 Gen 1");
    }

    #[test]
    fn pcie_bandwidth_grows_with_generation_and_width() {
        let g3x4 = Speed::Pcie {
            generation: 3,
            width: 4,
        }
        .mbps();
        let g4x4 = Speed::Pcie {
            generation: 4,
            width: 4,
        }
        .mbps();
        let g4x2 = Speed::Pcie {
            generation: 4,
            width: 2,
        }
        .mbps();
        assert!(g4x4 > g3x4);
        assert!(g4x4 > g4x2);
    }
}
