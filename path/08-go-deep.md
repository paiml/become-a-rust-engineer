# Step 8: Go deep and get hired

**Goal:** one area where you go beyond the basics, and a clear way to show it.

You now have a tool, a release, and a service that runs. That's a solid general base. What makes you memorable is depth in one area, so stop trying to learn all of Rust and pick a direction.

## Choose a direction

Start from what you already know. A network administrator who learns Rust, or a data analyst who learns Rust, has an advantage that a general beginner doesn't.

| Direction | You may like it if... | Start with |
|---|---|---|
| Backend services | You enjoyed steps 6 and 7 | [Zero to Production in Rust](https://www.zero2prod.com/) (paid), [axum's examples](https://github.com/tokio-rs/axum/tree/main/examples) |
| Data engineering | You work with files, tables and pipelines | [Polars user guide](https://docs.pola.rs/), [rust-etl](https://github.com/alfredodeza/rust-etl) (ours), [data-prep-with-rust](https://github.com/paiml/data-prep-with-rust) (ours) |
| Python tooling | You know Python and want to speed parts of it up | [PyO3](https://pyo3.rs/), which connects the two languages |
| Machine learning | You want to run models or train them | [Aprender](https://github.com/paiml/aprender), from Pragmatic AI Labs |
| DevOps and platform tools | You automate things for other people | [rust-systems-programming](https://github.com/alfredodeza/rust-systems-programming) and [ci-cd-rust](https://github.com/alfredodeza/ci-cd-rust) (ours) |
| Embedded | You want your code to move or light up something | [The Embedded Rust Book](https://docs.rust-embedded.org/book/) |
| WebAssembly | You come from the web | [The wasm-bindgen guide](https://wasm-bindgen.github.io/wasm-bindgen/) |
| Systems and performance | You want to know what happens underneath | [Rust Atomics and Locks](https://mara.nl/atomics/), [Rust Performance Book](https://nnethercote.github.io/perf-book/) |

Not sure? Take a small taste of two of them, a weekend each, and continue with the one you kept thinking about.

## What to learn

- **The parts of Rust your direction needs.** This is the moment for what you skipped: lifetimes, advanced traits, macros or `unsafe`. Learn them because your project asks for them
- **How experienced people think.** [Crust of Rust](https://www.youtube.com/playlist?list=PLqbS7AVVErFiWDOAVrPt7aYmnuuOLYvOa) by Jon Gjengset is long, detailed and worth it. [Rust for Rustaceans](https://rust-for-rustaceans.com/) (paid), by the same author, is the natural next book
- **The field, not only the language.** A Rust data engineer needs to know data. A Rust backend engineer needs to know databases and networks

## Build

Make one project that is clearly yours. You have two good options:

- **Grow what you have.** Take your tool much further in your chosen direction
- **Start the ambitious one.** Pick something you care about enough to keep working on for a few months. It shouldn't be easy, because then everyone would have it

Give it an interface that people can see: a page, a dashboard, a terminal interface or a good demo. Work that stays invisible is hard to show. [projects.md](../projects.md) has ideas and a checklist.

## Get hired

[career.md](../career.md) covers this part in detail. In short:

1. **Look beyond "Rust engineer".** Search for backend, platform, systems, infrastructure and embedded roles that mention Rust. Many teams use it next to another language
2. **Bring Rust to where you already are.** A small internal tool at your current job is real experience, and often easier than getting a new job first
3. **Talk to people before you need something from them**
4. **Practice explaining your project out loud.** What it does, one hard problem, one thing you would change

## You're ready when

There's no final exam. You're ready to apply when:

- [ ] Your best project is easy to find, easy to understand, and used by someone, even if that's only you
- [ ] You can explain ownership, error handling and one trade-off without preparing
- [ ] You have worked on someone else's code
- [ ] You can say what you want to work on in one sentence

You don't need to meet every requirement in a job post. Apply, and learn from what happens.

## If you want more structure

Everything in this path works without paying for anything. If you'd rather follow a plan with video lessons and a project from start to finish, we have a [Rust program for building a command-line tool](https://github.com/paiml/rust-fundamentals-applied-program) (ours, `paid`; the plan and the project brief are free to read).

---

**Back to:** [the path](../README.md#the-8-steps) · [Projects](../projects.md) · [Career](../career.md)
