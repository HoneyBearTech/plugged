// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `plugged` command's help: an overview, one page per command, and
//! topics (`filter`, `json`, `privacy`). Written so a person or an AI
//! agent can learn the whole command from `plugged help` alone.

pub const OVERVIEW: &str = "\
plugged: every port, link and device on this computer, and whether each runs
as fast as it can. Read-only: it never changes a driver, a setting or a device.

Usage: plugged <command> [options]

Commands:
  summary            Counts and the issues found (the default with no command)
  list [FILTER...]   Devices, one per line; FILTER narrows them
  device <ID|NAME>   Everything about one device: speeds, port, driver, notes
  ports              Ports and slots, and what's plugged into each
  issues             Issues only; exit code 1 when there are any
  tui                The same in an interactive screen, for servers and SSH
  watch              A line whenever a device comes, goes or changes speed
  leftovers          Windows: devices, pairings and drivers it keeps but doesn't use
  report             A full report: --md (default), --json or --csv
  agents             A guide for AI agents and scripts that use this command
  skill              The same as an agent skill (SKILL.md) for Claude Code and others
  mcp                MCP server on stdin/stdout for AI apps (turn on: Settings › AI agents)
  help [TOPIC]       This page, a command's page, or: filter, json, privacy

Options (on commands that print data):
  --json             JSON instead of text; the fields are stable (plugged help json)
  --all              Include hidden devices (virtual adapters, software devices)
  --ids              Include OS device IDs (they can contain serial numbers)

Exit codes: 0 done; 1 issues found (issues) or a file couldn't be written;
            2 wrong usage (unknown command, missing argument)

Examples:
  plugged                              what's connected, and any problems
  plugged list bus:usb is:slow         USB devices running below their best
  plugged device \"Samsung T7\" --json   one device in full, as JSON
  plugged issues --json                issues for a script; exit 1 if any
  plugged report --json --to /mnt/share   this computer's report for Fleet

Each command has its own page: plugged help <command>, or plugged <command> --help.
";

pub const SUMMARY: &str = "\
plugged summary: how many devices, how many links run at full speed, and every
issue found. Running plugged with no command does the same.

Usage: plugged summary [--json]

Text: one line of counts, then one line per issue (kind and title).
JSON: { schema, plugged, devices, ports, links, links_at_full_speed,
        issues: { bad, warn, info }, issue_list: [ISSUE...], notes: [..] }
      ISSUE is described in: plugged help json

Exit code: 0.
";

pub const LIST: &str = "\
plugged list: every connected device, one per line, with the speed it runs at
and the best it could do.

Usage: plugged list [FILTER...] [--all] [--json]

FILTER: plain words and field keys, all of which must match. For example:
  plugged list bus:usb               USB devices
  plugged list is:slow               devices below their best speed
  plugged list kind:storage -bus:usb storage that isn't on USB
  plugged list samsung speed:<10g    words and keys together
  Every key: plugged help filter

Options:
  --all    include hidden devices (virtual adapters, software devices)
  --json   { schema, count, devices: [DEVICE...] } (plugged help json)

Each device's handle (d-xxxxxxxx) is in the JSON and in the last column of
the text; pass it to `plugged device` for the full story.

Exit code: 0, also when nothing matches.
";

pub const DEVICE: &str = "\
plugged device: everything Plugged knows about one device: where it's
connected, the speed it runs at and its best, what limits it, the port,
driver, notes (things that look slow but are normal) and its issues.

Usage: plugged device <ID|NAME> [--json] [--ids]

ID|NAME: a handle from `plugged list` (d-3f2a1b9c), the device's full name, or
part of a name that matches only one device (case doesn't matter).

Options:
  --json   one DEVICE object with every field (plugged help json)
  --ids    also the OS's device IDs (os_ids); they can contain serial numbers

Exit code: 0; 2 when nothing matches or the name matches several devices
(the message lists them with their handles).
";

pub const PORTS: &str = "\
plugged ports: every port and slot Plugged found (USB ports, PCIe and M.2
slots, the memory slots, display outputs), its best speed, and the devices on it.

Usage: plugged ports [--json]

JSON: { schema, ports: [{ name, bus, spec, capable, devices: [{ id, name, running }] }] }

Exit code: 0.
";

pub const ISSUES: &str = "\
plugged issues: only the problems, each with advice: missing drivers, devices
Windows reports a problem with, links below their best, dropouts, network
links that are slow or erroring, drives reporting poor health.

Usage: plugged issues [--json]

Severities: bad (broken), warn (slower or worse than it should be), info
(worth knowing, often expected: a 5 GbE card on a 1 Gbps router).
JSON: { schema, count, issues: [ISSUE...] } (plugged help json)

Exit code: 1 when there are any issues, else 0. For a script or cron job:
  plugged issues > /dev/null || echo \"Plugged found issues\"
";

pub const TUI: &str = "\
plugged tui: devices, issues and ports in an interactive screen in the
terminal. Made for servers and SSH: no desktop or GPU needed. It updates by
itself when something is plugged in or out.

Usage: plugged tui

Keys: arrows or j k move, Tab or 1 2 3 switch between Devices, Issues and
Ports, Enter opens the details, / filters (plugged help filter), a shows
virtual devices, F5 or r scans again, ? lists the keys, q quits.

It only looks: nothing in it changes a device or a setting. Colours are your
terminal's own; set NO_COLOR=1 for none.

Exit code: 0; 2 when it isn't run in a terminal (scripts: list, watch).
";

pub const WATCH: &str = "\
plugged watch: one line each time a device is connected or disconnected, a
drive drops out and comes back by itself, or a link changes speed. Runs until
you stop it (Ctrl+C). It waits for the system to report changes: no polling.

Usage: plugged watch [--json]

JSON: one object per line:
  { schema, at (unix seconds), event, device (handle), name, detail }
  event: connected, disconnected, dropout or speed

Only events go to stdout. No serial numbers. For example, a log on a server:
  plugged watch --json >> /var/log/plugged.jsonl

Exit code: 0 when the reader goes away; 1 when the system can't report
changes.
";

pub const LEFTOVERS: &str = "\
plugged leftovers (Windows): what Windows remembers but doesn't use: devices
that aren't connected (Device Manager's hidden devices), paired Bluetooth
devices that aren't connected, and third-party driver packages, each marked
safe, careful or leave.

Usage: plugged leftovers [--json] [--ids]

Plugged never removes anything. The way to remove each is in the output:
a pnputil command for an administrator terminal (devices: shown with --ids,
because instance IDs can contain serial numbers), Device Manager, or for
Bluetooth, Settings › Bluetooth & devices › Devices › Remove device.

On macOS and Linux it says there's nothing to list. Exit code: 0.
";

pub const REPORT: &str = "\
plugged report: the whole picture in one file.

Usage: plugged report [--md | --json [--ids] | --csv]
       plugged report --json --to DIR

  --md     Markdown (the default): issues, then a table of devices
  --json   the full model: devices, ports, the board and issues, with this
           computer's name and the time (what Fleet reads)
  --ids    with --json: also the OS's device IDs and raw properties, which
           can contain serial numbers
  --csv    one row per device: name, kind, bus, running, capable, and the
           vendor and product IDs
  --to DIR write DIR/<this computer>.json for Fleet (many computers in one
           view through a shared folder). Run it from cron or Task Scheduler:
             0 * * * * plugged report --json --to /mnt/homelab/plugged

Note: serial numbers are left out unless you add --ids (plugged help privacy).
For agents, prefer list/device/issues --json: they're smaller.

Exit code: 0; 1 when --to can't write the file.
";

pub const AGENTS: &str = include_str!("../../../docs/agents.md");

/// An agent skill for the command (Claude Code and others read SKILL.md):
/// `plugged skill > ~/.claude/skills/plugged/SKILL.md`.
pub const SKILL: &str = include_str!("../../../docs/skill/SKILL.md");

pub const MCP: &str = "\
plugged mcp: run as a Model Context Protocol server on stdin/stdout, so AI
apps (Claude Desktop, Claude Code, Cursor, VS Code and others) can ask
Plugged directly. Read-only: no tool changes anything, and none uses the
network.

Usage: plugged mcp

Off until you turn it on in Plugged: Settings › AI agents › Let AI apps read
Plugged. While it's off, a client gets that message instead of tools.

Tools: summary, list_devices (filter, include_hidden), device (id),
       issues, ports, leftovers (Windows); see plugged agents for details.

Add it to an MCP client, for example Claude Code:
  claude mcp add plugged -- plugged mcp
or a client's JSON config:
  { \"mcpServers\": { \"plugged\": { \"command\": \"plugged\", \"args\": [\"mcp\"] } } }
On Windows the command is plugged.exe from Plugged's bin folder (on PATH after
the installer), or the full path to it.

Exit code: 0 when the client closes stdin.
";

pub const FILTER: &str = "\
Filters (plugged list, and list_devices in MCP): plain words and field keys.
Every word and key must match. Case doesn't matter.

Plain words match anywhere in a device's text: its name, kind, bus, port,
maker, vendor:product IDs (0781:5581), facts like the part number, its
issues' titles, and its handle.

Keys:
  bus:usb       the bus name starts with this: usb, pcie, sata, nvme,
                bluetooth, display, audio, network, memory, system, other
  kind:storage  the kind starts with this: storage, display, audio, input,
                network, memory, system, camera, printer, other
  is:slow       running below the device's best
  is:problem    a missing driver or a problem the OS reports
  is:removable  a drive you can eject
  is:connected  connected now (is:off: remembered but not connected)
  speed:<5g     the link it runs at: < <= = >= >, with g (Gbps) or m (Mbps):
                speed:>=10g  speed:480m  speed:<1g

A - in front turns a key round: -bus:bluetooth, -is:slow.

Examples:
  plugged list is:slow -bus:pcie
  plugged list kind:storage speed:<10g
  plugged list 046d                    a vendor ID
";

pub const JSON: &str = "\
JSON output (--json and the MCP tools). Every top-level object has
\"schema\": 1; a field changes meaning or goes away only with a new number.
New fields can appear at any time: ignore ones you don't know.

DEVICE (list gives the first group; device gives all of it):
  id            handle for this device: d- and 8 hex digits, stable while
                the device is
  name          its name (or the name the user gave it)
  kind          Storage, Display, Audio, Input, Network, Memory, System...
  bus           USB, PCIe, SATA, NVMe, Bluetooth, Display, Audio, Memory, System...
  bus_label     e.g. \"USB 3.2 Gen 2 · port 3\", \"PCI Express\"
  running       the speed it runs at: \"10 Gbps\", \"PCIe 4.0 x4\", \"6000 MT/s\",
                \"165 Hz\"; null when the OS doesn't say
  capable       the best it could do (the device's or the port's limit)
  slow          true when running is below capable (and it isn't idling)
  connected     false for remembered devices (Bluetooth pairings)
  hidden        a virtual or software device (only with --all)
  port          the port or slot's name, or null
  problem       a missing driver or an OS-reported problem
  -- device only --
  standard      the standard behind the speed: \"USB 3.2 Gen 1\", \"8 GT/s per lane\"
  limit         what holds it back when slow: port, hub, cableoradapter, unknown
  lanes_from    PCIe: cpu or chipset (shared with everything behind it)
  slot, port_spec, port_capable, maker, vendor_id, product_id (\"0x046D\"),
  has_driver, problem_code, driver { service, version, date, provider },
  removable, battery_pct, polling_hz, power_ma (USB: what it asks for),
  link          network: { interface, wireless, up, mbps, full_duplex,
                errors, signal, channel... }
  health        drives: { status, temperature_c, wear_pct, power_on_hours... }
  facts         { \"Part number\": \"...\", \"Slot\": \"...\" }: whatever else is known
  notes         [\"Runs at PCIe 1.0 now and can go up to 2.0...\"]: normal
                things that look slow, or things Plugged can't judge
  issues        [ISSUE...] for this device
  os_ids        only with --ids: the OS's IDs (can contain serial numbers)

ISSUE: { device (handle), device_name, severity (bad|warn|info),
         kind (problem, driver, speed, dropout, network, health),
         title, advice }
";

pub const PRIVACY: &str = "\
Privacy. Plugged sends nothing anywhere: no telemetry, no account. Nothing in
this command uses the network.

What an AI agent reads may be sent to its model's provider, so the agent
output (list, device, issues, ports, leftovers and every MCP tool) leaves out
anything that can carry a serial number: OS device IDs, raw OS properties and
Leftovers' remove commands. Ask for them with --ids (MCP: include_ids), only
when you need them, for example to remove a leftover device.

report --json, Fleet's format, leaves them out too: instance_ids and raw are
empty, and id and port are short stand-ins. With --ids it has them all; keep
those files to yourself.
";

/// A command's or topic's page.
pub fn page(topic: &str) -> Option<&'static str> {
    Some(match topic {
        "summary" => SUMMARY,
        "list" => LIST,
        "device" => DEVICE,
        "ports" => PORTS,
        "issues" => ISSUES,
        "tui" => TUI,
        "watch" => WATCH,
        "leftovers" => LEFTOVERS,
        "report" => REPORT,
        "agents" => AGENTS,
        "skill" => SKILL,
        "mcp" => MCP,
        "filter" | "filters" => FILTER,
        "json" => JSON,
        "privacy" => PRIVACY,
        _ => return None,
    })
}
