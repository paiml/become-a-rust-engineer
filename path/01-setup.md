# Step 1: Set up and start in public

**Goal:** Rust runs on your machine, and you have a public repository with your name on it.

Most people treat setup as something to get out of the way. Treat it as your first release. From here on, you only have to improve what is already there.

## What to learn

- **`rustup` and `cargo`.** The first installs and updates Rust. The second creates projects, builds, runs, tests and manages dependencies. You will use Cargo every day.
- **`rust-analyzer`.** This editor extension shows types and errors while you type. Don't write Rust without it: seeing the type of every value teaches you a lot on its own.
- **The formatter and the linter.** `cargo fmt` ends arguments about style. `cargo clippy` suggests better Rust, like a patient reviewer. Start using both now, while your project is small.
- **Enough Git to be useful.** Clone, add, commit, push, and reading the status of your repository. Branches can wait until step 5.

## Where to learn it

**Free video lessons (ours), in order**

1. [Coding in the browser with GitHub Codespaces](https://ds500.paiml.com/videos/2phia/?utm_source=github&utm_medium=repo&utm_campaign=become-a-rust-engineer) (8 min). Start here if you can't install software on your computer
2. [Installing Rust and Cargo](https://ds500.paiml.com/videos/5sia4/?utm_source=github&utm_medium=repo&utm_campaign=become-a-rust-engineer) (6 min)
3. [A tour of VS Code](https://ds500.paiml.com/videos/zppkt/?utm_source=github&utm_medium=repo&utm_campaign=become-a-rust-engineer) (8 min)
4. [Turning on Rust Analyzer](https://ds500.paiml.com/videos/t3ml4/?utm_source=github&utm_medium=repo&utm_campaign=become-a-rust-engineer) (4 min)
5. [Using Rust Analyzer](https://ds500.paiml.com/videos/rf72q/?utm_source=github&utm_medium=repo&utm_campaign=become-a-rust-engineer) (7 min)
6. [Cargo tools: dependencies, formatting and linting](https://ds500.paiml.com/videos/5cccf/?utm_source=github&utm_medium=repo&utm_campaign=become-a-rust-engineer) (11 min)

**If you prefer to read**

- [rustup.rs](https://rustup.rs/): the official installer
- [The Rust Book, chapter 1](https://doc.rust-lang.org/book/ch01-00-getting-started.html): installation and your first project
- [rust-setup](https://github.com/alfredodeza/rust-setup) (ours): a template with Codespaces already configured
- [GitHub Skills](https://skills.github.com/) (free with an account): short, interactive lessons on Git and GitHub

## Build

- Create your first Cargo project and make it print one sentence: what you want to build and who it's for.
- Write a README with that same sentence.
- Push it to a public GitHub repository.

No idea what to build? Spend 15 minutes with [projects.md](../projects.md#find-an-idea) and pick something. You can change your mind later.

## You're ready when

- [ ] You can clone your own repository into a new folder and run it from there
- [ ] Your editor shows a mistake before you run anything
- [ ] You know what `Cargo.toml` and `Cargo.lock` are for
- [ ] The repository is public

## For your portfolio

Publishing an almost empty project feels strange. Do it anyway. The history will show how you started and that you kept going. A finished project that appears in a single commit can't show that.

## Skip for now

Nightly Rust, custom build settings, and the perfect editor setup, these can be entertaining, but will slow you down or even frustrate you.

---

**Next:** [Step 2: Learn to think in Rust](02-fundamentals.md)
