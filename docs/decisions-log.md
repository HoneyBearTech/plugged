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
