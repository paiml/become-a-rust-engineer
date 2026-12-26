# Step 2: Learn to think in Rust

**Goal:** when the compiler says no, you understand why and know what to try.

This is where many people quit. Variables, loops and functions feel familiar, and then the compiler refuses something that would work in any other language. That doesn't mean you're bad at Rust. You have reached the one truly new idea in it, and it gets easier with repetition.

I highly recommend using an AI tool to help you understand the errors. I've used them a lot when starting with Rust and is an excellent way of grasping the terminology.

## What to learn

### The basics

- Variables, basic types and functions
- `if`, `for`, `while` and `match`. You will use `match` far more than you expect
- **Immutability by default.** Values don't change unless you say so, which makes code easier to read later
- **Shadowing.** Reusing a name for a new value is normal in Rust, even if it looks odd at first

### Ownership and borrowing

The most important topic in the whole path. Know these well:

- Every value has one owner, and it's cleaned up when that owner goes away
- Passing a value can *move* it, so you can't use it afterwards
- Borrowing lets others look at a value, or change it, without taking it
- You can have many readers or one writer at a time, never both

The practical skill is deciding, for each function, whether it needs to **read** something, **change** it, or **keep** it. Once you ask that question out of habit, most compiler errors stop being a mystery.

Copying a value with `clone` to get unstuck is fine while you learn. Doing it everywhere without knowing why it helped is not.

### Errors are values

- `Option` means there may be nothing there. `Result` means it may have failed
- The `?` operator passes an error to whoever called you
- `unwrap` stops the program when something goes wrong. It's fine for experiments and tests, and a bad surprise in a tool someone else runs

### Reading compiler errors

This is a skill, so practice it. Read the whole message, from top to bottom, before you change anything. It often suggests the fix. Each error code also has a longer explanation in the [error index](https://doc.rust-lang.org/error_codes/).

## Where to learn it

- [rust-fundamentals](https://github.com/alfredodeza/rust-fundamentals) (ours): from variables to error handling, with a lab
- [The Rust Book, chapters 2 to 4 and 9](https://doc.rust-lang.org/book/): if you read one chapter twice, make it [chapter 4, on ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [The interactive edition of the book](https://rust-book.cs.brown.edu/), from Brown University: adds quizzes and diagrams. Try it if ownership doesn't click the first time
- [Rustlings](https://github.com/rust-lang/rustlings): do these **while** you read, not after

## Build

Write two or three very small programs, each one doing a single thing with input that can go wrong. For example: check that a number is in a valid range, count the lines and words in a file, or find the longest line.

Then try to break them. Give them no input, the wrong input, and a file that doesn't exist.

## You're ready when

- [ ] You can explain a "borrow of moved value" error to someone else, without notes
- [ ] You can say why a function borrows a value instead of taking it
- [ ] You use `?` and know what it does
- [ ] Bad input gives a clear message in your programs, not a crash

You don't have to master ownership to continue. You need to recognize it. The rest comes from building.

## For your portfolio

Keep a notes file in your repository with each error that stopped you and what fixed it, one or two lines each. It helps you now. Later it gives you honest answers to "tell me about something difficult you learned", and plenty to post about.

## Skip for now

- **Lifetime annotations.** The compiler works most of them out. Learn them the first time it asks you
- **Smart pointers** such as `Rc` and `RefCell`. You will know when you need them
- **Macros and `unsafe`**
- **Writing a linked list.** A classic exercise elsewhere, and a very hard first project in Rust

I think lifetimes can feel somewhat advanced, and you don't need to go into it just yet. 

## Using AI while you learn

An assistant can write all of this for you, and you would learn very little from it. Write your version first, then ask it to explain an error or criticize your code. A good test is if you can delete everything and get close in a rewrite. Resist letting AI doing all for you.

## Stuck?

Ask at [users.rust-lang.org](https://users.rust-lang.org/). It has a help category and beginners are welcome. Include the full error and a link from the [Rust Playground](https://play.rust-lang.org/) so people can see the problem.

---

**Next:** [Step 3: Model your data](03-model-your-data.md)
