# Pass map (fork)

| Date | Job | What shipped or was found | PR |
|---|---|---|---|
| 2026-12-28 | repo-audit | Read-only review of upstream ee45835: 3 security, 19 bug, 5 privacy findings, AGENTS.md drift, upstream-only CI items | [#1](https://github.com/HoneyBearTech/plugged/pull/1) |
| 2026-12-28 | find-box-crash | B1: Ctrl+Backspace in the find box no longer crashes on wide spaces; `delete_last_word` in `plugged-core/src/query.rs` with tests; upstream branch `team/find-box-crash-upstream` | [#2](https://github.com/HoneyBearTech/plugged/pull/2) |
| 2026-12-29 | bt-search-names | P1: on Windows, "Search online" for a Bluetooth device leaves out the owner's name; `search_name` moved to `plugged-probe/src/common.rs`, recognises more English owner forms on every system; Windows treats any Bluetooth-connected device as Bluetooth; upstream branch `team/bt-search-names-upstream` | [#3](https://github.com/HoneyBearTech/plugged/pull/3) |
| 2026-12-29 | linux-eject-parts | B2: Linux Safe eject unmounts only the drive's own partitions (from sysfs) or the drive itself, never another drive with a similar name; mount entries decoded and links followed; upstream branch `team/linux-eject-parts-upstream` | [#4](https://github.com/HoneyBearTech/plugged/pull/4) |
| 2026-12-29 | install-script-dir | B3: `tools/install.ps1` deletes `-Dir` only if it is empty or holds only a portable copy of Plugged (no links, names compared exactly), checks again just before deleting, prepares the new copy beside `-Dir` and checks it first, keeps the settings if replacing fails, closes only Plugged running from that folder, and uninstall touches only its own shortcut | [#5](https://github.com/HoneyBearTech/plugged/pull/5) |
