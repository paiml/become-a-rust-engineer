# Step 6: Learn async and build a service

**Goal:** a small HTTP API with tests, and a clear idea of when async is worth it.

Backend services are a common use of Rust at work, and async is a large part of how they are written. It's also the second place where people get stuck, so don't start here before you're comfortable with ownership.

The tricky thing here is that you may have already built a CLI. But sometimes you can turn a CLI into an HTTP service! If that doesn't map out, then you can come up with something that will work better as an HTTP service.

This part can be really challenging. If you feel incredibly stuck, take the parts that are useful like tracing and move on. Come back when you feel better about this.

## What to learn

### Concurrency first

Learn threads, channels and shared state **before** async. Rust stops you from sharing data unsafely between threads, and the ideas behind that (`Send`, `Sync`, `Arc` and `Mutex`) come back in every service.

### Async

- **What it's for:** waiting on many things at once, such as network requests. It doesn't make calculations faster
- **Futures do nothing until you await them.** This surprises people coming from JavaScript
- **You need a runtime.** Choose [Tokio](https://tokio.rs/). Most of the ecosystem is built around it
- **Don't block.** Slow work inside async code holds everything else up. This is the most common mistake

### HTTP services

- Methods, status codes, JSON, and how to design a small API that makes sense
- One framework. Choose [axum](https://docs.rs/axum/latest/axum/), made by the Tokio team. Actix Web is also good, and you'll see it in some of our examples
- Validating input. Never trust what arrives over the network
- Testing requests without starting a real server

### Databases

- Basic SQL. You can't avoid it in backend work
- Start with SQLite, because there is nothing to install or run. Move to PostgreSQL when you have a reason
- [SQLx](https://docs.rs/sqlx/latest/sqlx/) is a good default for async services. You write real SQL, and it can check it while compiling

I think by default you should always start with SQLite, it is easy to reason about, nice to work with, and simple enough to add in projects. You can always upgrade later to a larger network-based database like PostgreSQL

### Seeing what happens

Learn structured logging with [tracing](https://docs.rs/tracing/latest/tracing/) now. You'll depend on it in step 7, when you can't attach a debugger.

## Where to learn it

- [The Rust Book, chapters 16 and 17](https://doc.rust-lang.org/book/): concurrency, then async
- [Tokio's tutorial](https://tokio.rs/tokio/tutorial): the best next step after the book
- [Comprehensive Rust](https://google.github.io/comprehensive-rust/): it has a full section on concurrency, including async
- [axum's examples](https://github.com/tokio-rs/axum/tree/main/examples): one for almost anything you'll need
- [rust-for-sqlite](https://github.com/paiml/rust-for-sqlite) (ours): SQL and SQLite from Rust, with labs
- [rust-monitoring-logging](https://github.com/alfredodeza/rust-monitoring-logging) (ours): logging and metrics in a Rust service
- [Zero to Production in Rust](https://www.zero2prod.com/) (paid): the most complete book on building a backend service in Rust

## Build

Give your tool an API. Because you kept the logic in a library, most of the work is already done.

1. Start with two endpoints: one that reads and one that writes.
2. Return the right status code when the input is wrong.
3. Save the data in a database.
4. Test a request that works and one that should fail.

If an API makes no sense for your tool, build a small service around something else you care about. A made-up feature is hard to explain in an interview.

## You're ready when

- [ ] You can explain when async helps and when it doesn't
- [ ] Wrong input never crashes the service
- [ ] Your data survives a restart
- [ ] You can follow one request through your logs

## For your portfolio

Document the API in your README and draw a small diagram of how the pieces fit. Add one paragraph about a trade-off you made, such as why you chose SQLite. Interviewers like asking about those.

## Skip for now

- **Microservices.** One service is enough
- **Writing your own runtime, or learning `Pin` in depth.** Interesting, and not needed to build services
- **GraphQL and gRPC**, unless a job you want asks for them

---

**Next:** [Step 7: Deploy it and keep it running](07-deploy.md)
