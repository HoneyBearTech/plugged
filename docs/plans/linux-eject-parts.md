# Plan: linux-eject-parts

## What Sean asked for

"start the Linux eject fix": item B2 on the roadmap.

## What we found

- Safe eject is the only action in Plugged that changes anything (the repo's
  guidelines, section 1). On Linux it unmounts each mounted partition of the
  drive with `udisksctl unmount`, then powers the drive off with `udisksctl
  power-off` (`eject` in `crates/plugged-probe/src/linux.rs`).
- It finds the partitions by how their names start: anything in
  `/proc/mounts` that starts with the drive's name and continues with digits
  or "p". So ejecting the card `/dev/mmcblk1` also unmounts `/dev/mmcblk10p1`,
  a partition of a different card, and `/dev/nvme0n1` catches `/dev/nvme0n10p1`.
  Ejecting one drive can unmount another.
- macOS (`diskutil eject` of one disk) and Windows (the system's eject of one
  device) don't have this problem.
- Another contributor's open pull request upstream (#23) changes lines in the
  same file just above `eject`, ending at its doc comment.

## What we'll change

Steps 1 to 3 are one commit.

1. **Ask Linux which partitions belong to the drive.** Linux lists a drive's
   partitions in sysfs: each one is a folder under `/sys/class/block/<drive>/`
   that holds a `partition` file (other folders there, such as `holders` or
   `queue`, don't). `eject` reads that list (a read, like the rest of the
   Linux probe) and unmounts only mount entries that are the drive itself or
   one of those partitions. A mount entry that is a full path but a link (such
   as `/dev/disk/by-uuid/...`) is resolved to its real device first; entries
   that aren't paths (`proc`, `tmpfs`) are skipped. What gets unmounted is the
   real device path (`/dev/mmcblk1p1`). This is split into two small functions
   so both can be tested without a real drive:
   - reading the partition names from a folder (tested on a made-up folder
     with partition and non-partition entries, and on a missing folder);
   - picking the mount entries, given the mount list, the partition names and
     a way to resolve links (tested with a made-up resolver).
   The checks on the drive name, the `udisksctl` calls and the doc comment
   above `eject` stay as they are (the doc comment is left alone so upstream
   #23 still applies cleanly).
   *Check:* unit tests with a made-up `/proc/mounts` holding `mmcblk1p1`,
   `mmcblk10p1`, `nvme0n1p1`, `nvme0n10p1`, a partitioned drive `sdb` with
   `sdb1` mounted, an unpartitioned drive `sdc` mounted as a whole, a link to
   `mmcblk1p1`, and `proc`/`tmpfs` lines: ejecting `mmcblk1` picks only
   `mmcblk1p1` (also through the link), `nvme0n1` only `nvme0n1p1`, `sdb` only
   `sdb1`, `sdc` only `sdc`; a drive with nothing mounted picks nothing. No
   test or check ever runs a real eject.
2. **If the partition list can't be read** (for example the drive was just
   unplugged), only an entry for the drive itself is unmounted. udisks refuses
   to power off a drive while one of its partitions is still mounted, so the
   user sees that error and nothing else is touched. It never falls back to
   matching by name. A link whose name the kernel wrote with escaped
   characters (such as a space as `\040`) that can't be resolved is left alone
   in the same safe way.
3. **Changelog:** under `## [Unreleased]`, `### Fixed`, in plain words: on
   Linux, Safe eject of a memory card or NVMe drive could also unmount a
   partition of another one with a similar name.
4. **Checks and commit,** with the same commands as the project's automatic
   checks: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets
   --locked -- -D warnings`; `cargo clippy -p plugged-probe --all-targets
   --locked -- -D warnings` also with `--target x86_64-pc-windows-msvc` and
   `--target aarch64-apple-darwin`; `cargo
   test --locked` for plugged-core, plugged-probe and plugged-cli; the CLI
   smoke test (`list --all`, `ports`) and `tools/e2e_cli.py`. The desktop
   app's own tests can't run here (missing graphics libraries) and run in the
   project's automatic checks. Commit with sign-off, subject:
   `fix(probe-linux): eject only the drive's own partitions (F33)`.
5. **Upstream:** after approval, put the fix commit (steps 1-3, not this plan
   or the fork's notes) on the original project's latest `main` as
   `team/linux-eject-parts-upstream`. Sean opens the pull request with one
   click.
6. **Notes:** `docs/roadmap.md`, `docs/pass-map.md` and
   `docs/decisions-log.md` are updated on this branch only.

## Who's on it

Engineer, QA, Security Officer, a second security review (this touches the
only state-changing action and runs a system command), Auditor; plan review
before approval and a plain-English read of the final report. No separate
research step: the code was read while writing this plan.

## Risks

- The eject itself is never run here (the repo's guidelines forbid running
  it in tests), so only the partition matching is tested; the `udisksctl`
  calls don't change.
- Names other than `sd*`, `mmcblk*` and `nvme*` (for example `vd*` or `xvd*`)
  follow the same sysfs layout, so they are covered by the same rule.

## Out of scope

- Plugged's device list hides NVMe names like `nvme0n10` (only `n1` is
  shown per controller); that is separate. This fix only makes sure ejecting
  `nvme0n1` never touches `nvme0n10`'s partitions.

- Unmounting encrypted or LVM volumes that sit on the drive; today
  `power-off` refuses in that case and says so, and that stays.
- Other eject behaviour on Windows and macOS.
