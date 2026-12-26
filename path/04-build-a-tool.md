# Step 4: Build a tool you will use

**Goal:** a command-line tool that solves a small problem for you, and that someone else can run.

This is the most important step in the path, so far you have been learning foundations, but now you get to build. 

Choose something **you** will use. A tool you run every day gets better, because you'll notice every rough edge. A tool you made "for the portfolio" stops improving the day you publish it.

If you want a ready-made repository with some free videos you can use our [Build a Rust CLI](https://github.com/paiml/rust-fundamentals-applied-program) program. No need to subscribe, first lessons are free and the repository will give you guidance on how to get started with a CLI.

## What to learn

- **Separate the logic from the interface.** Keep the real work in a library and leave the main program thin. Your code becomes testable, and you can reuse it in step 6
- **Arguments and help.** Use [clap](https://docs.rs/clap/latest/clap/). It's the common choice, and it gives you validation and a help page
- **Reading and writing files.** [serde](https://serde.rs/) is how Rust programs turn data into JSON, TOML and other formats, and back. You will meet it everywhere
- **Errors people can act on.** Say what you were trying to do and what went wrong. Learn [thiserror](https://docs.rs/thiserror/latest/thiserror/) for libraries and [anyhow](https://docs.rs/anyhow/latest/anyhow/) for programs, and why they are different
- **Good manners in a terminal.** Results and error messages go to different places, exit codes mean something, and nobody's files get deleted without asking
- **Two kinds of tests.** Unit tests check one function. Integration tests use your tool from the outside, as a person would. Start with what would annoy you if it broke

## Where to learn it

- [Command Line Applications in Rust](https://rust-cli.github.io/book/): a short book that covers most of this step
- [The Rust Book, chapters 7, 11 and 12](https://doc.rust-lang.org/book/): organizing code, testing, and a small project that brings it together
- [rust-cli-example](https://github.com/alfredodeza/rust-cli-example) (ours): a small starting point, with a lab
- [advanced-rust-cli](https://github.com/alfredodeza/advanced-rust-cli) (ours): subcommands, environment variables, logging and errors
- [applied-rust](https://github.com/alfredodeza/applied-rust) (ours): building, documenting and testing a library

## Build

1. Write the usage section of your README **first**. If the commands look awkward there, they will be awkward to use.
2. Build the one command that makes the tool useful. Only one.
3. Install it on your computer and use it for real for a few days.
4. Write down everything that annoys you as GitHub issues, then fix the top three.
5. Give the README to one person and watch them try it **without helping**. Wherever they stop is your next fix.

See [projects.md](../projects.md) for ideas and for how to size one.

## You're ready when

- [ ] You have used your tool at least five times for something real
- [ ] The built-in help is enough to understand it
- [ ] Bad input gives a clear message, not a crash
- [ ] Your main program has almost no logic in it
- [ ] Someone else ran it by following your README

## For your portfolio

- Put a screenshot or a short terminal recording at the top of the README. Many people won't read further than that
- Pin the repository on your GitHub profile
- Write a short post: the problem you had, what you built, and one thing Rust made you think about

## Skip for now

Colors, plugins, configuration files and full terminal interfaces. They're fun, and they don't matter until the main command is something you'd miss.

## Stuck?

- **It feels too big:** cut it to one command that does one useful thing, and finish that
- **It already exists:** almost everything does. Yours only has to fit how you work
- **You stopped using it:** find out why. Either fix that, or pick a problem you have more often

---

**Next:** [Step 5: Make it trustworthy](05-quality.md)
