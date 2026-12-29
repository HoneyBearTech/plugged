# Roadmap (fork)

Fix-up work this fork plans to send upstream. From the review of
2026-12-28 ([report](reports/2026-12-28-repo-audit.md)). Each item is one
pull request to upstream.

## Next
- [~] B1: find-box Ctrl+Backspace crash on multi-byte spaces (fixed in PR #2; upstream [PR #21](https://github.com/TriptoAfsin/plugged/pull/21) open)
- [~] P1: Windows Bluetooth names in web searches (fixed in PR #3; upstream PR next)
- [ ] B2: Linux Safe eject matches only its own partitions
- [ ] B3: `install.ps1` refuses to delete a folder that isn't Plugged's
- [ ] B4, B5, B6: update probe file, failed-eject marker, full event log not saved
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
- [ ] Upstream requests (workflows, signing, repo settings): open as issues upstream

## Done
- [x] Whole-repo review (2026-12-28)
