# Roadmap (fork)

Fix-up work this fork plans to send upstream. From the review of
2026-12-28 ([report](reports/2026-12-28-repo-audit.md)). Each item is one
pull request to upstream.

## Next
- [x] B1: find-box Ctrl+Backspace crash on multi-byte spaces (PR #2; merged upstream as [#21](https://github.com/TriptoAfsin/plugged/pull/21))
- [x] P1: Windows Bluetooth names in web searches (PR #3; merged upstream as [#24](https://github.com/TriptoAfsin/plugged/pull/24))
- [x] B2: Linux Safe eject matches only its own partitions (PR #4; merged upstream as [#25](https://github.com/TriptoAfsin/plugged/pull/25))
- [~] B3: `install.ps1` only deletes an empty folder or Plugged's own (PR #5; upstream PR after approval)
- [ ] B4: update probe file (on hold: covered by another change being sent upstream)
- [ ] B5, B6: failed-eject marker, full event log not saved
- [ ] Docs: AGENTS.md, SPECIFICATION.md, DESIGN.md, PRIVACY.md up to date; `deny.toml`

## After telling the maintainer privately
- [ ] S1: Windows setup weakness (details held privately; reported privately 2026-12-29)
- [ ] S2: Linux updater weakness (details held privately; reported privately 2026-12-29)

## Later
- [ ] B7 to B19 and P2 to P5 (see the report)
- [ ] Find box: the 80-character limit can be passed by one keystroke that brings several characters (e.g. a letter plus a combining accent from an input method); found in the B1 review
- [ ] Bluetooth owner names in other forms: other languages ("AirPods von Sam", "AirPods de Sam"), punctuation after the owner ("AirPods (Sam's)", "Sam's-AirPods"), other apostrophe-like characters, and a name that is only an owner ending in s' ("James'", unchanged from before); found in the P1 review
- [ ] Copied issue text on Windows: a Bluetooth device listed under another connection type keeps the owner in copied titles (`plugged-core/src/issues.rs` `model()` checks only the Bluetooth bus); advice can name a failing part ("Sam's Keyboard Audio"); found in the P1 review
- [ ] Issue menu: copying from a menu left open after its device was removed falls back to the full title with the device's own name; found in the P1 review
- [x] Linux Safe eject: the drive is named by its /dev path only, so if it is unplugged and another drive takes the same name before the eject runs, the other drive could be ejected (found in the B2 review; fixed upstream in ce5d553)
- [ ] `install.ps1`, case-sensitive folders only (Windows folders set to tell `a` from `A`, rare): a `data.part` holding both `settings.json` and `SETTINGS.json` is accepted; an uninstall of a copy whose program files use other capitals says "No copy of Plugged was found" and doesn't mention the settings it removed; found in the B3 review
- [ ] `install.ps1` messages: "run the script again" after a partial uninstall should say to add `-Uninstall`; "Nothing was changed" after the second check may follow closing a running Plugged; found in the B3 review
- [ ] `install.ps1`: a folder entered through a link isn't recognised as PowerShell's current folder (the delete then fails and the script stops safely); a `-Dir` in a cloud-synced folder may be refused as a link; found in the B3 review
- [ ] Upstream requests (workflows, signing, repo settings): open as issues upstream

## Done
- [x] Whole-repo review (2026-12-28)
