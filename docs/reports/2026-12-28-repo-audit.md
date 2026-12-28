# Review of Plugged at ee45835 (2026-12-28)

A read-only review of the whole repository, with special attention to the
repo's guidelines (AGENTS.md). Nothing was changed. The fork was identical to
upstream (`TriptoAfsin/plugged`) main at `ee45835`.

Who looked: a researcher (guidelines rule by rule, builds and tests), two
independent security reviews (one of them with the security scan), and an
independent bug review. Most findings below were reported by two or more of
them; the ones marked **checked** were also confirmed by reading the code.
Windows and macOS code was read but not built or run (the review ran on
Linux).

## In plain words

- Plugged's most important rule, "only read, never change the computer",
  holds for every call that inspects hardware.
- Safe eject is the one feature meant to change something, and on Linux a
  bug lets it also disconnect a second drive with a similar system name.
- Other bugs worth fixing first: a crash when deleting a word in the search
  box, and the Windows install script wiping the whole folder you tell it to
  install into (pointing it at `C:\Tools` would delete everything there).
- Device names that can contain a person's name ("Sam's AirPods") reach web
  searches on Windows, and reports and exports on every system, which
  breaks the project's own privacy rule.
- Two security problems in the installer and updater should go to the
  maintainer privately before any public fix (details held back here).
- AGENTS.md is out of date in several places: it names files that don't
  exist, sets a memory target the app doesn't meet, leaves out how to build
  and test, and requires a safety check of third-party code (`cargo deny`)
  that can't run, because its settings file is missing and the automatic
  GitHub checks never run it.
- Some fixes need changes to the project's automatic GitHub build checks,
  signing keys (which prove a download is genuine) or repository settings,
  which only the original author can make; those are listed separately.

## Builds and tests (Linux)

| Command | Result |
|---|---|
| `cargo fmt --all --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| `cargo test -p plugged-core -p plugged-probe -p plugged-cli --locked` | pass (85 tests) |
| `cargo test --workspace --locked` | the desktop app's tests didn't link here (missing X11 dev packages on this machine, not a code fault) |
| `plugged-cli list --all`, `ports` | pass |
| `python3 tools/e2e_cli.py`, `python3 tools/check_locales.py` | pass |
| `cargo deny check` | can't run: no `deny.toml` in the repo |
| The security scan | 18 medium, 0 high: unmaintained or advised crates in `Cargo.lock` (most via `gpui`); `serde_json` and `url` have fixed versions available |

## Security (send privately first)

Upstream has no `SECURITY.md` and private vulnerability reporting is off, so
these two are kept short here. The details are held by the team and will be
shared with the maintainer through a private channel.

| # | Where | Problem | Severity |
|---|---|---|---|
| S1 | Windows setup program | A weakness that other software on the computer could use to gain administrator rights. **checked** | high |
| S2 | Linux updater | A weakness in how a downloaded update is kept before it's installed. **checked** | high |
| S3 | update path, release workflow | Updates are checked against a checksum file from the same release, with no signature. Needs maintainer keys and a workflow change. | medium |

## Bugs worth fixing first

| # | Where | Problem | Severity |
|---|---|---|---|
| B1 | `crates/plugged/src/view.rs:2726-2729` | Ctrl+Backspace in the find box panics when the text holds a multi-byte space (U+3000 from CJK input, U+00A0 from a paste): `i + 1` isn't a character boundary. Use `i + c.len_utf8()`. **checked** | high |
| B2 | `crates/plugged-probe/src/linux.rs:168-182` | Safe eject matches partitions by name prefix, so ejecting `/dev/mmcblk1` also unmounts `/dev/mmcblk10p1` (same for `nvme0n1` / `nvme0n10`). The only state-changing action can touch a second drive. Match the parent device through sysfs. **checked** | high |
| B3 | `tools/install.ps1:44,90` | `-Dir` is deleted recursively without a check: `-Dir C:\Tools` wipes that folder. Refuse a folder that isn't empty and isn't a Plugged install. **checked** | high |
| B4 | `crates/plugged/src/install.rs:148-153` | The "can I update here?" check writes and then deletes `.plugged-update-probe`, truncating an existing file of that name (or a symlink's target). Use exclusive creation. **checked** | medium |
| B5 | `crates/plugged/src/view.rs:1092-1106`, `plugged-core/src/dropout.rs` | A failed Safe eject leaves the device marked as ejected, so its next real dropout isn't reported. | medium |
| B6 | `crates/plugged/src/view.rs:755-773` | History is saved only when the number of events changes; once the log is full (5,000) it stops saving. | medium |
| B7 | `crates/plugged-cli/src/lib.rs:206`, `mcp.rs:95` | The CLI and MCP server always pass an empty dropout log, so `plugged issues` exits 0 while the app shows a dropout. | medium |
| B8 | `crates/plugged-probe/src/linux.rs:365-379,515-534` | A USB drive behind a hub is attached to the hub, not the drive; several drives behind one hub overwrite each other. | medium |
| B9 | `windows/health.rs:36-57`, `macos.rs:419-442` | Drive health is matched by model name, so two identical drives can share one verdict and a failing one can show Healthy. | medium |
| B10 | `windows/cm.rs:235,308` | No retry on `CR_BUFFER_SMALL`: a device arriving mid-query gives an empty device list, and Leftovers can then call connected devices absent. | medium |
| B11 | `crates/plugged-probe/src/linux.rs:999` | The hotplug watcher stops for good on `ENOBUFS` or `EINTR`. | medium |
| B12 | `plugged-core/src/query.rs:60-118` | `bus:nvme`, `bus:sata`, `kind:camera`, `kind:printer` can't match; `speed:<5g` compares a monitor's refresh rate in Hz. | low |
| B13 | `crates/plugged/src/view.rs:778-794` | A health warning that gets worse (warn to failing) isn't notified again. | low |
| B14 | `crates/plugged/src/update.rs` | Pre-release versions compare as text (`beta.10` < `beta.2`). | low |
| B15 | `plugged-cli/src/mcp.rs` | Tool arguments aren't validated (a wrong type becomes "no filter"), input lines are unbounded, invalid UTF-8 ends the session. | low |
| B16 | `plugged-core/src/fleet.rs:76-82` | One unreadable issue makes Fleet show the computer as having no issues. | low |
| B17 | `macos.rs:1170` | Byte slicing can panic on a non-ASCII part number. | low |
| B18 | `plugged-cli/src/data.rs:85-101` | Two devices with the same exact name: the first is used instead of the documented "ambiguous" error. | low |
| B19 | UI (`view.rs:598`, `tray_view.rs:323`, `fleet_view.rs:64`) | Some file reads and a `hostname` call run on the UI thread (AGENTS.md rule 7). | low |

## Privacy (AGENTS.md section 3)

| # | Where | Problem |
|---|---|---|
| P1 | `windows/mod.rs:833-838` | Windows uses a Bluetooth device's own name as its search query, so "Sam's AirPods Pro" sends "Sam's" to the search engine. Linux and macOS already strip it (`bt_common::search_name`). **checked** |
| P2 | `plugged-core/src/report.rs`, `fleet.rs`, `view.rs:747` | Device names and the user's renames go into reports, Fleet files and MCP output by default. |
| P3 | `windows/mod.rs:406,507`, `plugged-core/src/events.rs:94-145` | On Windows, `events.json` and the Log can hold full OS instance IDs, which can include serial numbers (PRIVACY.md says they don't). |
| P4 | `linux.rs:1169`, `model.rs:476-495` | Linux interface names such as `enx<MAC>` put a MAC address into exports. |
| P5 | `report.rs:56-72` | Device-supplied names aren't cleaned: a name starting with `=` runs as a formula when the CSV is opened in a spreadsheet. |

## AGENTS.md and the other docs

AGENTS.md is a good set of rules, but several of them no longer match the code:

- §2.5 names a `plugged-theme` crate that doesn't exist (colours live in
  `crates/plugged/src/theme.rs`), and says "once F65 lands" although the 13
  Fluent catalogs are in. One colour literal sits outside the theme
  (`tray.rs:41`, `tray_linux.rs:44`).
- §2.10 says "once the licence is chosen"; it's AGPL-3.0-or-later, and every
  source file already has its SPDX header.
- §2.11 requires `cargo deny check` to pass, but there's no `deny.toml` and
  no CI step.
- §1 and §2.4 say every OS call is in `plugged-probe` and the UI never calls
  an OS API; the UI crate's notifications and Linux tray do (`notify.rs`,
  `tray_linux.rs`). Either allow them or move them.
- §2.8 points to performance budgets the app doesn't meet today (idle memory
  under 40 MB in SPECIFICATION.md §2; `docs/perf.md` measured 77-83 MB).
- §4 asks for device fixtures in `tests/fixtures/<os>/*.json`; there are
  none for Linux or macOS, and no JSON snapshots at all.
- `unsafe` blocks need a `// SAFETY:` comment, but no lint checks it
  (`clippy::undocumented_unsafe_blocks` would).
- Not covered: the e2e checks (`tools/e2e_cli.py`), the Linux packages a
  build needs, that `vendor/gpui-0.2.2` is generated by `tools/patch_gpui.py`,
  the translation check, the minimum Rust version (1.95) never being tested,
  and how to check Windows or macOS code without those machines.

Other docs: SPECIFICATION.md names crates that don't exist (`plugged-ids`,
`plugged-theme`), says CI runs on tags and runs `cargo deny` (neither is
true), still asks which licence to use, and gives the tree view the wrong
shortcut. DESIGN.md gives two different minimum window sizes. PRIVACY.md
doesn't mention `events.json` or the MCP server.

## For the upstream maintainer only

These need workflow, key or repo-setting changes that a contributor can't
make in a pull request:

- Workflows have no top-level `permissions:`, and actions are pinned by tag,
  not commit SHA; no Dependabot.
- `appimagetool` is downloaded from a moving `continuous` tag without a
  checksum, inside the release job.
- `release.yml` publishes without running tests, and even when a platform
  build failed.
- No `cargo deny` / `cargo audit` job, and no minimum-Rust-version job.
- No `SECURITY.md`, private vulnerability reporting is off, and `main` isn't
  protected.
- Release signing (S3).

## Suggested order of fix-up pull requests

Small, self-contained ones first. Each would be one pull request to upstream.

1. B1 - find-box crash, with a test.
2. P1 - Windows Bluetooth search names.
3. B2 - Linux eject matches only its own partitions, with a test.
4. B3 - `install.ps1` refuses to delete a folder that isn't Plugged's.
5. B4, B5, B6 - small state fixes (one PR each).
6. Docs: bring AGENTS.md, SPECIFICATION.md, DESIGN.md and PRIVACY.md up to
   date, and add `deny.toml` (the CI step stays an upstream request).
7. S1 and S2, after the maintainer has been told privately.
8. B7 onward, P2 to P5: larger or need the maintainer's view (for example,
   whether user renames may appear in exports).

Upstream draft PR #17 changes the desktop app widely, so UI fixes should stay
small to avoid conflicts.
