# Plan: find-box-crash

## What Sean asked for
"start the search box crash fix" (item B1 of the review in
`docs/reports/2026-12-28-repo-audit.md`).

## What we found
- In the main window's find box, Ctrl+Backspace (or Alt+Backspace) deletes
  the last word. The code (`crates/plugged/src/view.rs:2726-2730`) finds the
  last space and cuts the text one byte after it.
- Some spaces take more than one byte: the full-width space U+3000 that
  Chinese and Japanese typing produces, and the no-break space U+00A0 that
  often comes with pasted text. Cutting one byte after them lands in the
  middle of a character, and Rust stops the whole app (a panic).
- It's the only place in the app that edits text this way; the other text
  boxes delete one whole character at a time, which is safe.

## What we'll change
1. Add a small function to the find box's filter code
   (`crates/plugged-core/src/query.rs`, which already holds the find box's
   filter syntax, F53) that removes the last word and always cuts at a
   whole character. It uses the standard "trim from the end" text tools
   instead of counting bytes by hand. Today's behaviour stays otherwise:
   trailing spaces go with the word, the space before the word stays.
   It lives in the core library rather than the desktop app so its tests
   can run on any machine.
   *Checked by:* new unit tests in the same file - plain text (`foo bar`),
   a full-width space (`日本語　テスト`), a no-break space, a full-width
   space at the end (`foo　`), mixed spaces (`a 　b`), text with no
   spaces, empty text, and only spaces.
2. Use that function in the find box (`crates/plugged/src/view.rs`), in
   place of the line that cut the text at a byte position, and correct the
   comment above it (it says the space before the word is deleted; it
   isn't).
   *Checked by:* compiling and linting the desktop app (`cargo clippy`).
   Linking it needs graphics libraries this machine doesn't have, so the
   full build and the desktop app's tests run in the original project's
   CI on Windows, macOS and Linux.
3. Add a line to `CHANGELOG.md` under `## [Unreleased]`, `### Fixed`.
   *Checked by:* reading it.
4. Run the repo's checks: formatting (`cargo fmt --all --check`), lint for
   the whole workspace (`cargo clippy --workspace --all-targets --locked
   -- -D warnings`), and the tests of everything except the desktop window
   (`cargo test -p plugged-core -p plugged-probe -p plugged-cli --locked`).
   Commit subjects follow the repo's style and name the feature, e.g.
   `fix(find): delete the last word at a character boundary (F53)`.
5. For the pull request to the original project: after approval, fetch the
   original project's latest `main` (it may have moved past `ee45835`), and
   put the fix commits (steps 1-3 only, not this plan or the fork's notes)
   on a separate branch, `team/find-box-crash-upstream`, starting from it.
   Sean opens the pull request from that branch with one click; the
   original project's CI then builds and tests it on every system. (This
   fork's own CI didn't run on its last pull request, so that is likely the
   first full build.)
6. The fork's notes (`docs/roadmap.md`, `docs/pass-map.md`,
   `docs/decisions-log.md`) are updated on this branch only.

## Who's on it
Engineer, QA, Security Officer, Auditor; plan review before this PR and a
plain-English check before the final approval. No separate research (the
review already covered it).

## Risks
- The desktop app can't be linked on our Linux machine (missing graphics
  libraries), so it is compiled and linted here, and fully built and tested
  only by the original project's CI once the pull request is opened there.
  The new tests sit in the core library, so they do run here.
- The original project's draft PR #17 changes `view.rs` a lot; the change
  there is kept to a couple of lines so it shouldn't conflict.

## Out of scope
- Every other finding in the review.
- Any change to how the find box looks or which keys it uses.
