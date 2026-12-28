# SPDX-License-Identifier: AGPL-3.0-or-later
"""Check the translations in crates/plugged-core/locales against en.ftl.

    python tools/check_locales.py            every language
    python tools/check_locales.py de ja      these

Reports missing, extra and repeated messages, values ({ $name }) that don't
match the English, and a device name that isn't first (copying an issue swaps
it for the model). `cargo test -p plugged-core` checks the same against the
code; this needs no build, so it suits translators.
"""

import re
import sys
from pathlib import Path

DIR = Path(__file__).resolve().parent.parent / "crates/plugged-core/locales"


def read(path: Path) -> tuple[dict[str, str], list[str]]:
    messages: dict[str, str] = {}
    problems: list[str] = []
    current = None
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if m := re.match(r"([a-z][a-zA-Z0-9_-]*) = ?(.*)$", line):
            current = m[1]
            if current in messages:
                problems.append(f"line {n}: {current} is there twice")
            messages[current] = m[2]
        elif line.startswith((" ", "\t")) and current:
            messages[current] += "\n" + line
        elif line.strip() and not line.startswith("#"):
            problems.append(f"line {n}: not a message: {line[:60]}")
    return messages, problems


def values(text: str) -> set[str]:
    return set(re.findall(r"\$([a-zA-Z0-9_-]+)", text))


def check(path: Path, english: dict[str, str]) -> list[str]:
    messages, problems = read(path)
    problems += [f"missing: {k}" for k in english.keys() - messages.keys()]
    problems += [f"not in English: {k}" for k in messages.keys() - english.keys()]
    for key in english.keys() & messages.keys():
        ours, theirs = messages[key], english[key]
        if not ours.strip():
            problems.append(f"{key}: empty")
        if values(ours) != values(theirs):
            problems.append(f"{key}: has {sorted(values(ours))}, English {sorted(values(theirs))}")
        if ours.count("{") != ours.count("}"):
            problems.append(f"{key}: braces don't pair up")
        if "{" not in theirs and ("{" in ours or "\n" in ours):
            problems.append(f"{key}: must be plain text on one line")
        if "->" in ours and not re.search(r"(?m)^\s*\*\[", ours):
            problems.append(f"{key}: a choice needs a default, *[other]")
        if theirs.startswith("{ $device }") and not ours.startswith("{ $device }"):
            problems.append(f"{key}: must start with the device name")
    return sorted(problems)


def main() -> int:
    english, _ = read(DIR / "en.ftl")
    wanted = sys.argv[1:] or sorted(p.stem for p in DIR.glob("*.ftl") if p.stem != "en")
    bad = 0
    for tag in wanted:
        problems = check(DIR / f"{tag}.ftl", english)
        print(f"{tag}: {'ok' if not problems else f'{len(problems)} problems'}")
        for p in problems:
            print(f"  {p}")
        bad += len(problems)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
