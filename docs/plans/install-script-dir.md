# Plan: install-script-dir

## What Sean asked for

"start the install script fix": roadmap item B3, `install.ps1` refuses to
delete a folder that isn't Plugged's.

## What we found

- `tools/install.ps1` (the one-line Windows installer) takes `-Dir` for where
  to install. When installing, and when uninstalling, it deletes that whole
  folder (`Remove-Item $Dir -Recurse -Force`, lines 44 and 90) without
  looking at what is in it. `-Dir C:\Tools` would wipe `C:\Tools`.
- It also stops any running `plugged.exe` whose path merely starts with the
  same letters as `-Dir` (`C:\Plug` matches `C:\Plugged-portable`), and a
  relative `-Dir` is used as given.
- A Plugged portable copy is easy to recognise: `plugged.exe`,
  `bin\plugged.exe` and `LICENSE.txt` together (the same test the in-app
  updater uses for the portable zip). Settings may sit in a `data` folder
  beside them, which the script already keeps.
- Nothing on this machine can run PowerShell yet.

## What we'll change

All in `tools/install.ps1`, plus a changelog line. One commit.

1. **Read `-Dir` once, correctly.** An empty `-Dir` is refused. `-Dir` is
   turned into a full path with PowerShell's own path rules (so `-Dir
   .\Plugged` means the folder in the current PowerShell folder, even if it
   doesn't exist yet), a trailing `\` is dropped, and everything after
   (`bin`, the shortcut, the PATH entry) uses that path. Every file command
   takes the path literally (`-LiteralPath`), so names with `[` or `]`
   work.
2. **Only delete a folder that is Plugged's and nothing else.** A small
   function decides whether `-Dir` may be replaced (install) or removed
   (uninstall). It is accepted only if it doesn't exist, or it is a real
   folder (not a link or junction) and either:
   - it is empty, counting hidden files; or
   - it holds a Plugged portable copy (`plugged.exe` and `bin\plugged.exe`)
     and nothing except the portable zip's own files: `plugged.exe`, `bin`
     (holding only `plugged.exe`), `README.md`, `CHANGELOG.md`,
     `LICENSE.txt`, `NOTICE.txt`, and the settings folder `data`; none of
     them a link or junction.
   Anything else (a drive's top folder, a folder with other files, a setup
   install with its uninstaller, the folder PowerShell is currently in or a
   folder above it) is refused with a plain message naming the folder and
   saying nothing was changed. Install checks before downloading; uninstall
   checks before removing anything.
3. **Fail safely when replacing.** Install no longer ignores a failed
   delete: if the old folder can't be removed completely (a file in use),
   it stops with a message before moving the new copy in, and the settings
   it copied are left where the user can find them (the message says
   where). The new copy is only moved in once the old folder is gone.
4. **Only close Plugged running from that folder.** Running copies are
   matched on the folder plus `\`, so `C:\Plug` no longer matches
   `C:\Plugged-portable`.
5. **Uninstall's message** says when a `data` folder (settings kept beside
   the program) was removed with it, instead of only mentioning
   `%APPDATA%\Plugged`.
6. **Changelog:** under `## [Unreleased]`, `### Fixed`, one line, e.g.
   "Windows: the install script no longer deletes a folder given with -Dir
   unless it's empty or holds only Plugged."
7. **Checks:**
   - The new path and folder code goes in small functions at the top of the
     script, so they can be tested on their own. Reviewers install
     PowerShell 7 from its release archive into a throwaway folder under
     their own working folder (no system install, nothing elevated; removed
     afterwards), load just those functions with PowerShell's parser
     (without running the rest of the script), and run them against test
     folders: missing, empty, empty with a hidden file, a Plugged copy, one
     with `data`, one with an extra file, a link (refused), a name with
     `[ ]`, a relative path after changing folder, a trailing `\`, the
     current folder. Windows-only cases (drive roots like `C:\`, junctions)
     are checked as text and by reading.
   - The whole script is parsed for syntax, and read line by line for
     anything Windows PowerShell 5.1 (what most people run it in) doesn't
     support. The download, install and PATH parts are never run here.
   - The usual repo checks still pass (`cargo fmt --all --check`, workspace
     clippy, tests for plugged-core, plugged-probe and plugged-cli).
   - Commit with sign-off, subject: `fix(install): install.ps1 only deletes
     an empty folder or Plugged's own`.
8. **Upstream:** after approval and merge, a `team/install-script-dir-upstream`
   branch with the fix commit on the original project's latest `main`, and
   a link that opens the upstream pull request form already filled in, for
   Sean.

## Who's on it

Engineer, QA, Security Officer, Auditor; plan review before approval and a
plain-English read of the final report. (The script deletes files and
installs software, so a second security review runs too.)

## Risks

- **Not run on Windows.** PowerShell 7 on Linux can check the syntax and the
  folder logic, but not Windows PowerShell 5.1, drive roots or junctions;
  those are checked by reading. The author should try an install, a
  reinstall and an uninstall on Windows.
- **Someone who reinstalls into a folder with other files** (even files
  they added next to Plugged) now gets a refusal instead of losing those
  files. That is the point; the message says to move them or choose an
  empty folder.
- **Very old portable copies** with fewer files still pass; one unpacked by
  hand next to other files is refused.

## Out of scope

- The macOS/Linux `install.sh`.
- The other roadmap items (B5, B6, docs).
