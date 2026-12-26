# Projects

Building something and improving it over time teaches you more than any resource in this guide. This page helps you pick an idea, keep it small enough to finish, and know when it's ready to show.

If you want a ready-made repository with some free videos you can use our [Build a Rust CLI](https://github.com/paiml/rust-fundamentals-applied-program) program. No need to subscribe, first lessons are free and the repository will give you guidance on how to get started with a CLI.

Resist to just have AI build it for you. But it is OK and recommended to have an AI assistant to help you through when you are stuck. Always ask your agent (if using one) why it is making certain decisions. 


## Find an idea

The best project is one you will use yourself. Look for it in your own week:

- What do you do by hand, again and again? (this is the foundation for automation!)
- What do you keep in a spreadsheet or a notes file that would like to be a tool?
- Which command or website do you use often and find annoying?
- What do you care about outside of work? Music, running, cooking, games and photography all have data

You don't need an original idea. "Another task tracker" that fits how you work, and that you really use, beats an original idea that nobody uses.

## One idea that grows

You don't need a project per step. One idea can take you through the whole path:

| Steps | What the project is | What it shows |
|---|---|---|
| 1 to 3 | A few types and tests | You can model a problem |
| 4 | A tool you use | You can finish something useful |
| 5 | A release with CI and documentation | You work like an engineer |
| 6 and 7 | A service that runs | You can build and operate a backend |
| 8 | Something deep in one direction | You have a specialty |

## Ideas by size

### Small: steps 3 to 5

- **Duplicate finder:** scans a folder and reports repeated files. You practice files, hashing and not deleting things by accident
- **Log summarizer:** turns a large log into counts and the most common errors. You practice iterators and speed
- **Personal tracker:** books, workouts, expenses or plants. You practice modeling and storage
- **Format converter:** between two formats you really use. You practice parsing and errors
- **Folder organizer:** sorts downloads or photos by rules. You practice testing code that touches files

### Medium: steps 6 and 7

- **Your tracker as a service:** the same data from your phone or another computer
- **Link checker or uptime monitor:** checks many sites at once and tells you when one fails. A very natural use of async
- **Webhook receiver:** reacts to events from GitHub or another service and does something useful
- **A small search tool** for your own notes or documents, similar to a "Second Brain"

### Ambitious: step 8

- **A Python package with a Rust core** that makes something you use faster, with honest measurements
- **A data pipeline** that runs on a schedule, checks its input and publishes a report
- **A terminal dashboard** for a system you look after. See [Ratatui](https://ratatui.rs/)
- **A sensor or device** at home, from the hardware to a chart
- **A small key-value store**, to learn how databases work underneath, you can use SQLite here too.

## Keep it small enough to finish

- **Write what it won't do.** A short list in the README protects you from yourself
- **Make the first version easy.** One feature that works is a release
- **Work in small sessions.** Thirty minutes most days beats one long weekend a month
- **Finish before you start again.** The new idea will still be there. Write it down and go back

If you haven't used the project by the end of step 4, change it or pick another one. No need to stress out on something that is boring and not helping you get better skills.

## Is it ready to show?

Someone who opens your repository will give it about a minute. Check it from their side:

- [ ] The first line says what it does and who it's for
- [ ] There's a screenshot, a recording or a link near the top
- [ ] They could install it and try it by following the README
- [ ] The checks are passing
- [ ] It explains one decision and why you made it
- [ ] It says what doesn't work yet
- [ ] The history shows steady work

Two projects like this are better than ten unfinished ones. Pin the good ones and archive the rest.

## What makes a project forgettable

- It's a tutorial with the name changed
- The README is the default one, or a list of technologies
- You can't explain a part of it because you didn't write it or you let your agent do it for you.
- It solves a problem that you don't have and never talked to anyone about

---

**Back to:** [the path](README.md#the-8-steps)
