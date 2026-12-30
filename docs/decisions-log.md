# Decisions log (fork)

## 2026-12-28 - repo-audit

- **Security details held back from the public report.** The fork is
  public and upstream has no `SECURITY.md` and private vulnerability
  reporting off. S1 and S2 are named only in general terms until the
  maintainer has been told privately. Rejected: publishing full details
  (would expose users of the current release before a fix).
- **How the maintainer is told (owner's choice).** A short public issue on
  the upstream project, with no details, asking the maintainer to turn on
  private vulnerability reporting or give a private contact. The owner posts
  it from his own account; the details follow through that channel.
  Rejected: an email (no public address to send it to was chosen).
- **Workflow problems are upstream requests, not fork PRs.** This fork's
  rules don't allow changing `.github/workflows`, so they're listed for the
  maintainer.
- **Fix branches start from upstream main**, so pull requests to upstream
  don't carry this fork's notes files (`docs/roadmap.md`, `docs/pass-map.md`,
  `docs/decisions-log.md`, `docs/reports/`).
- **Rejected findings:**
  - Possible cross-site scripting in `docs/mockups/window.html:126` (from the
    security scan): a static mockup; the URL parameter only picks between
    fixed values.
  - Portable mode trusting `data\settings.json` beside the program, and
    `latest.url` from settings: anyone who can write those files already
    controls the user's account; kept as a low note, not a finding.

## 2026-12-28 - find-box-crash

- **The helper lives in `plugged-core/src/query.rs`**, next to the find
  box's filter syntax, so its tests run without the desktop app's graphics
  libraries. Rejected: a one-line change in `view.rs` only (its test
  couldn't run on the team's machine).
- **Built on standard trimming** (`trim_end`, `trim_end_matches`) instead
  of byte offsets, so every cut is on a whole character. Behaviour is
  unchanged wherever the old code didn't crash (checked against about two
  million generated strings).
- **The upstream branch carries only the fix commit**, rebuilt on the
  original project's latest main, without the plan or the fork's notes.
- **Not fixed here:** the find box's 80-character limit can be passed by
  one keystroke that brings several characters. It was already there and
  can't crash; added to the roadmap as its own item.

## 2026-12-29 - bt-search-names

- **`search_name` moved to `plugged-probe/src/common.rs`**, which is built
  on every system, instead of `plugged-core`: only the probes use it, and its
  tests run on any machine. Rejected: keeping it in `bt_common.rs` (Linux and
  macOS only).
- **Owner removal is wider than the plan first said**, after review: capitals,
  all three apostrophe forms, "James'" style, a no-break space after the
  owner, and a second owner ("Sam's Mom's AirPods" gives "AirPods"). Linux and
  macOS get this too. Trade-off accepted: some product names lose words
  ("Rock's Speaker" searches for "Speaker"); nothing leaks a name. A name that
  is only an owner ("Sam's") searches for "Bluetooth".
- **Windows treats a device as Bluetooth** when its bus is Bluetooth or any of
  its nodes, or an ancestor of one, is Bluetooth-enumerated; a
  Bluetooth-connected device listed as USB keeps its IDs in the search but
  loses the owner. Rejected: checking the Bluetooth bus only (review showed
  devices whose group or parent is Bluetooth but whose bus isn't).
- **Not fixed here (pre-existing, added to the roadmap):** copied issue text
  for Bluetooth devices on another bus, advice naming a failing part, a stale
  issue menu, and owner forms in other languages or followed by punctuation.
- **A name that is only an owner ending in s' ("James'")** still searches
  as it is, as before this change: a closing quote looks the same, and the
  last fix round kept quoted product names ("Speaker 'Plus'") whole. Judged
  should-fix, not must-fix (no change from today, very unlikely as a whole
  device name); on the roadmap.
- **Windows and macOS code** was checked with the code checker for those
  targets on Linux, but not run; the Windows tests first run in the original
  project's automatic checks.

## 2026-12-29 - linux-eject-parts

- **Partitions come from sysfs** (`/sys/class/block/<drive>/<part>/partition`),
  not from names: the kernel's own list can't confuse `mmcblk1` with
  `mmcblk10`. Rejected: fixing the name rule (digits, or "p" and digits);
  it relies on naming conventions sysfs makes unnecessary.
- **If the list can't be read, only the drive itself is unmounted.** udisks
  refuses to power off a drive that still has a mounted partition, so the
  user sees an error and nothing else is touched. Never falls back to names.
- **Mount entries are decoded** (`\040` is a space) and links are followed
  before matching; what reaches `udisksctl` is always `/dev/<drive>` or
  `/dev/<one of its partitions>`. `/proc/mounts` is read as bytes so one
  mount point that isn't UTF-8 doesn't empty the list.
- **The doc comment above `eject` was left unchanged** so upstream PR #23,
  which edits the lines just above it, still applies cleanly.
- **Not fixed here (pre-existing, on the roadmap):** a drive unplugged and
  replaced under the same `/dev` name between the click and the eject.
- **Left as is (minor, pre-existing):** a mount source with a literal carriage
  return or form feed in its name is split there, so `/dev/sda1<CR>...` reads
  as `/dev/sda1`. It can only ever pick the ejected drive's own partition.
- **Test folder:** the partition test makes its own folder in the temporary
  directory with a unique name and owner-only access, and fails if it exists.

## 2026-12-29 - install-script-dir

- **Only an empty folder or a folder holding just Plugged may be deleted.**
  The allowed names are exactly the portable zip's files (`tools/package.py`),
  the settings folder `data`, Plugged's own `data.part` (only its two settings
  files), and `desktop.ini`/`Thumbs.db`, which Windows adds. Rejected: only
  checking that Plugged's files are present; a copy unpacked next to other
  files would still be wiped.
- **No links or junctions anywhere** in what may be deleted, including deep in
  `data`: older Windows PowerShell can follow a junction during a recursive
  delete. Rejected: inspecting only the top level.
- **Names are compared exactly, ignoring case** (ordinal), and two names that
  differ only by case are refused; the usual comparison treats invisible
  characters as absent.
- **Checked three times:** before downloading, after unpacking, and again
  right before the delete (after the settings copy), because the download and
  copy take time.
- **The new copy is prepared beside `-Dir` and checked first**, then renamed
  into place on the same drive. This also fixes `-Dir` on another drive, which
  older Windows PowerShell can't move a folder to. A failed replace keeps the
  prepared copy with the settings and says where it is.
- **Uninstall removes the Start menu shortcut only if it points into `-Dir`**,
  and says when no copy of Plugged was found.
- **Not changed:** a folder entered through a link isn't recognised as the
  current folder (Windows refuses the delete and the script stops safely).
- **Left for later (roadmap):** two cases that need case-sensitive folders
  (rare on Windows), and two message wordings; found in the last review round,
  after the two fix rounds.
- **Testing:** the new checks are small functions, tested on Linux with a
  throwaway PowerShell 7 (94 cases, including the uninstall steps with the
  system calls faked). Nothing ran on Windows or Windows PowerShell 5.1; the
  install itself was never run here.

