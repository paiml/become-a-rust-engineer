#!/usr/bin/env python3
"""Fail if too many links point to our own paid content (see CONTRIBUTING.md)."""

import re
import sys
from pathlib import Path

LIMIT = 0.20

# Everything on ds500 counts as paid, except these free sections.
FREE = re.compile(r"https://ds500\.paiml\.com/(videos|guides|events)/")
PAID = re.compile(
    r"https://ds500\.paiml\.com/"
    r"|https://(www\.)?coursera\.org/"
    r"|https://github\.com/paiml/[\w-]*applied-program"
    # Books written by Alfredo
    r"|https://www\.oreilly\.com/library/view/(practical-mlops|python-for-devops)/"
)

root = Path(__file__).resolve().parent.parent
links = set()
for page in [*root.glob("*.md"), *root.glob("path/*.md")]:
    links.update(re.findall(r"\]\((https?://[^)\s]+)\)", page.read_text(encoding="utf-8")))

if not links:
    sys.exit("No links found")

paid = sorted(link for link in links if PAID.match(link) and not FREE.match(link))
share = len(paid) / len(links)
print(f"{len(paid)} of {len(links)} unique links are ours and paid ({share:.0%}, limit {LIMIT:.0%})")
for link in paid:
    print(f"  {link}")
sys.exit(share > LIMIT)
