# Plan: bt-search-names

## What Sean asked for

"start the Bluetooth search fix": item P1 on the roadmap.

## What we found

- On Windows, the "Search online" button (F07) for a Bluetooth device searches
  for the device's whole name, so "Sam's AirPods Pro" sends "Sam's AirPods Pro"
  to the search engine (`crates/plugged-probe/src/windows/mod.rs`, where
  `search_query` is set). That breaks the privacy rule in the repo's guidelines
  (user names never go into search queries) and SPECIFICATION.md F07.
- Linux and macOS already strip the owner with `search_name` ("Sam's AirPods
  Pro" becomes "AirPods Pro"). It lives in
  `crates/plugged-probe/src/bt_common.rs`, which is only built on Linux and
  macOS, and it has no tests of its own.
- The same name also goes into **copied** issue titles on Windows (the "copy"
  button for an issue, meant for pasting into a search engine): for Bluetooth
  devices, `plugged-core/src/issues.rs` uses `search_query` as the device's
  model. Fixing `search_query` fixes those too. Issue titles shown in the
  window itself are unchanged.

## What we'll change

Steps 1 to 3 are one commit.

1. **Share the name cleaner with Windows.** Move `search_name` from
   `bt_common.rs` (Linux and macOS only) to `crates/plugged-probe/src/common.rs`
   (built on every system, and its tests run on any machine). The Linux and
   macOS Bluetooth readers (`linux_bt.rs`, `macos_bt.rs`) take it from there;
   what they show doesn't change. One small addition: if nothing is left after
   the owner's name ("Sam's "), it gives "Bluetooth" instead of an empty
   search. Tests: "Sam's AirPods Pro" and "Sam’s AirPods Pro" (curly
   apostrophe) give "AirPods Pro"; a name without an owner stays as it is;
   "Sam's " gives "Bluetooth".
   *Check:* the tests pass, including the existing Linux Bluetooth tests.
2. **Use it on Windows.** The few lines in `windows/mod.rs` that choose a
   device's search words become a small function that can be tested: a
   Bluetooth device gets its name without the owner; USB devices and
   everything else keep what they get today. Tests in the Windows test module
   cover a Bluetooth device (with and without vendor and product IDs), a USB
   device and another device. These tests only run on Windows, so the original
   project's automatic checks are the first to run them.
   *Check:* the code checker (`cargo clippy`) for the Windows and macOS
   targets passes on this machine; they compile those systems' code without
   running it.
3. **Changelog:** under `## [Unreleased]`, in plain words: on Windows, "Search
   online" for a Bluetooth device no longer includes the owner's name.
4. **Checks and commit,** with the same commands as the project's automatic
   checks: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets
   --locked -- -D warnings`; `cargo clippy -p plugged-probe --all-targets
   --locked -- -D warnings` with `--target x86_64-pc-windows-msvc` and with
   `--target aarch64-apple-darwin`; `cargo test --locked` for plugged-core,
   plugged-probe and plugged-cli; the CLI smoke test (`plugged-cli list --all`
   and `ports`) and `tools/e2e_cli.py`. The desktop app's own tests can't run
   here (this machine lacks the graphics libraries it links to), so they run
   only in the project's automatic checks. Commit with sign-off, subject:
   `fix(probe-windows): leave the owner's name out of Bluetooth searches (F07)`.
5. **Upstream:** after approval, put the fix commit (steps 1-3, not this plan
   or the fork's notes) on the original project's latest `main` as
   `team/bt-search-names-upstream`. Sean opens the pull request with one click.
6. **Notes:** `docs/roadmap.md`, `docs/pass-map.md` and
   `docs/decisions-log.md` are updated on this branch only.

## Who's on it

Engineer, QA, Security Officer, Auditor; plan review before approval and a
plain-English read of the final report. No separate research step: the code
was read while writing this plan.

## Risks

- Windows and macOS code is compiled and checked here but not run. The new
  Windows tests and the macOS Bluetooth reader first run in the original
  project's automatic checks, and the pull request says so.
- `search_name` only knows the English "'s" form. A name in another language
  ("AirPods von Sam", "AirPods de Sam") still goes out whole, as it does on
  Linux and macOS today.

## Out of scope

- Owner names in other languages (added to the roadmap as its own item).
- Device names in reports, Fleet files and MCP output (P2).
