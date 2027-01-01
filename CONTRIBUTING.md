# Contributing

Thank you for helping. Small changes are welcome, and a one-line pull request is a perfectly good one.

## Good first contributions

- Fix a broken link or a typo
- Tell us where a step confused you, by opening an issue
- Add a missing cost label
- Suggest a resource that is **better** than one already listed

## What gets in

This guide is short on purpose. A new resource should:

- Be useful for a specific step, and say why in one sentence
- Be current and maintained
- Do something the existing picks don't. If it does the same job better, propose replacing the old one
- Be free, or have a free option listed before it
- Have a cost label if it isn't completely free: `free with an account`, `paid` or `may cost money`

If you made it, say so in the pull request. That's fine, and we want to know.

## What doesn't

- **Code snippets and tutorials.** This is guidance, not a course. Link to material that teaches it well
- Long lists of tools without a recommendation
- Affiliate links, tracking links and advertising
- Pages marked "coming soon"

## Our own rule on paid links

At most 20% of the links in this guide can point to paid content made by us, and we aim for less than 10%. A check runs on every pull request. You can run it from the repository root with `rustc --edition 2021 scripts/check_paid_links.rs -o /tmp/check_paid_links && /tmp/check_paid_links`.

## Style

Write as if you were helping a colleague: short sentences, plain words, no hype. Be kind in issues and reviews.

By contributing, you agree that your contribution is shared under [CC BY 4.0](LICENSE).
