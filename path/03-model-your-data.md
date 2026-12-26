# Step 3: Model your data

**Goal:** the core of your own project, described with types that make mistakes hard to write.

In step 2 you learned the rules. Here you start to enjoy them. A good part of designing Rust software is choosing the right types, and when you choose well, whole groups of bugs won't compile.

## What to learn

### Structs and enums

- A **struct** is for things that go together. A task has a name *and* a due date
- An **enum** is for things that are one of several options. A task is pending, *or* in progress, *or* done
- Each option in an enum can carry its own data. You'll miss this in other languages

The idea to remember is **make invalid states impossible to represent**. If a pending task can't have a completion date in your types, you never need to check for one.

### Pattern matching

`match` makes you handle every case. When you add a new option later, the compiler shows you every place that needs a decision. Avoid a catch-all for your own enums, because it turns that help off.

### Traits

A trait describes what a type can do. Start with the ones you will use all the time:

- `Debug`, `Clone`, `PartialEq` and `Default`, which Rust can write for you
- `Display`, for showing a value to people
- `From`, for conversions

Writing your own traits comes later. Using the existing ones well comes first.

### Collections and text

- `Vec` for lists and `HashMap` for looking things up. They cover most of what you'll do
- `String` owns its text and `&str` borrows it. Store the first and accept the second

You may be asked about trees and linked lists in an interview. You will rarely write one at work.

### Iterators

Know how to transform, filter and collect a list without a manual loop. Iterators are everywhere in Rust code, so being able to *read* them matters as much as writing them. They are generally as fast as the loop you'd write by hand, so choose what is easier to read.

## Where to learn it

- [The Rust Book, chapters 5, 6, 8, 10 and 13](https://doc.rust-lang.org/book/): structs, enums, collections, traits and iterators
- [rust-structs-types-enums](https://github.com/alfredodeza/rust-structs-types-enums) (ours): one small example per idea, with a lab
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/): keep it open for the syntax
- [Exercism's Rust track](https://exercism.org/tracks/rust) (free with an account): do a few exercises, then read how other people solved them. The second part teaches more than the first
- [100 Exercises to Learn Rust](https://rust-exercises.com/100-exercises/): a good alternative if you want one continuous course

## Build

Describe your project's data before you write any of its features:

1. On paper, write down the nouns in your idea and the states each one can be in.
2. Turn them into structs and enums.
3. Add the two or three operations your project can't live without.
4. Write one test for each operation.

No files, no arguments and no interface yet.

## You're ready when

- [ ] Your types can't describe a situation that makes no sense
- [ ] You know when to use an enum instead of a boolean or a piece of text
- [ ] You can read an iterator chain out loud and say what it returns
- [ ] You have at least three tests of your own, and they pass

## For your portfolio

Add a short "How it works" section to your README with one design decision and why you made it. A sentence like that says more about how you think than a long list of technologies.

## Skip for now

- **Complicated generics.** Write the specific version first. Make it generic when you need it twice
- **Trait objects.** An enum is usually simpler when you know all the options

---

**Next:** [Step 4: Build a tool you will use](04-build-a-tool.md)
