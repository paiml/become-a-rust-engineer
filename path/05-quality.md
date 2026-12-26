# Step 5: Make it trustworthy

**Goal:** someone (not you!) can install your tool, use it, and contribute to it.

This might be surprisingly easy to reason about, but a lot of engineers (even in large corporations) fail here by not adding the supporting parts aside from the code: documentation, automation, tests, deployment. Make sure you add these and feel comfortable with them

## What to learn

- **Continuous integration.** Every change gets formatted, linted and tested automatically. Set it up once with GitHub Actions and you'll stop breaking things without noticing
- **Working with branches and pull requests**, even alone. Open one, read your own changes the next day, then merge. You will find something almost every time
- **Better tests and linting.** Test edge cases and failures as well as the happy path. When you fix a bug, write the test that would have caught it
- **Documentation.** Rust builds documentation from your comments and can run the examples in it as tests. Few languages make this so easy
- **Choosing dependencies.** Before you add a crate, check when it was last updated, how many people use it, how much it brings with it, and its license. Then check for known security problems with [RustSec](https://rustsec.org/)
- **Versions and releases.** Learn what [semantic versioning](https://semver.org/) promises, and [keep a changelog](https://keepachangelog.com/en/1.1.0/) for people
- **Reading other people's Rust.** Pick a small crate you use and read it. It's the fastest way to learn what good looks like

## Where to learn it

- [Building and testing Rust with GitHub Actions](https://docs.github.com/en/actions/tutorials/build-and-test-code/rust): the official guide
- [ci-cd-rust](https://github.com/alfredodeza/ci-cd-rust) (ours): example workflows for checks and container builds
- [The Cargo Book](https://doc.rust-lang.org/cargo/): read about dependencies and [publishing](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [How to write documentation](https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html): from the rustdoc book
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/): a checklist for making a library feel natural to Rust users
- [Effective Rust](https://www.lurklurk.org/effective-rust/): practical advice for people who know the basics
- [Blessed.rs](https://blessed.rs/crates): a short list of crates people commonly rely on, when you don't know which one to choose

## Build

1. Add CI that checks formatting, linting and tests on every push.
2. Write a test for the last bug you fixed.
3. Add a license, a changelog and a short contributing note.
4. Release a first version. Ready-made downloads on GitHub are enough, and [cargo-dist](https://axodotdev.github.io/cargo-dist/) can create them for you.

Publishing to crates.io is optional. Do it when you think other people will use your work, and remember it's permanent: you can mark a version as "don't use", but you can't replace it.

You can also tag a release in GitHub without the need to publish to crates.io. 

## You're ready when

- [ ] A broken change is caught before you merge it
- [ ] Someone can install your tool without asking you anything
- [ ] You can explain why each dependency is there
- [ ] You have released more than one version

## For your portfolio

Make your first contribution to someone else's Rust project. Improving documentation counts. [This Week in Rust](https://this-week-in-rust.org/) lists projects looking for contributors. A merged pull request shows that you can work with other people's code and accept feedback, which your own project can't show.

## Skip for now

- **100% test coverage.** Cover what matters
- **Performance work.** Measure first. If you do have a real problem, start with the [Rust Performance Book](https://nnethercote.github.io/perf-book/)
- **Several workspaces and crates.** One is enough for a small tool

---

**Next:** [Step 6: Learn async and build a service](06-services.md)
