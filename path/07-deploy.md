# Step 7: Deploy it and keep it running

**Goal:** your service runs somewhere that isn't your laptop, and you know when it has a problem.

Many portfolio projects end at "it works on my machine". A link that someone can open is stronger proof than a list of technologies, and you'll learn things that no local setup can teach you.

## What to learn

- **Containers.** What an image is, how to build one, and why Rust images can be very small. You need the basics, not everything
- **Configuration from the environment.** Ports, addresses and passwords don't belong in your code
- **Secrets.** Never commit them. If it happens, replace the secret. Deleting the commit isn't enough
- **One cloud.** The ideas transfer, so the one you choose matters less than finishing. Pick the one used where you want to work
- **Starting and stopping well.** A health check, and a clean shutdown that finishes the work in progress
- **Knowing it works.** Logs you can search, a few numbers worth watching (requests, errors, response time), and a way to go back to the previous version
- **What it costs.** Set a budget alert before you deploy anything, and delete what you don't use

> [!IMPORTANT]
> Many services that run containers for you don't keep local files. If you use SQLite, your data can disappear on the next restart. Find out where your data lives before you rely on it.

Designing a stateless (no data is saved) application might make it easier on you to deploy something, instead of having to figure out where to save things when deployed.

## Where to learn it

- [Docker's getting started guides](https://docs.docker.com/learn/): images and containers from the beginning
- [cloud.md](../cloud.md): free material for Rust on Azure, AWS and Google Cloud, with cost notes. **Read the cost section first**
- [rust-distroless-azure](https://github.com/alfredodeza/rust-distroless-azure) (ours): a Rust API in a small container, deployed with GitHub Actions
- [The Twelve-Factor App](https://12factor.net/): short, old, and still a good explanation of configuration, logs and processes

## Build

1. Put your service in a container and run it locally.
2. Deploy it by hand once, so you understand each part.
3. Then automate it, so a merge to your main branch deploys the new version.
4. Break something on purpose and find the cause using only your logs.
5. Write down how to deploy it, how to go back, and how to delete it.

> [!TIP]
> Don't want to pay for a server or leave a card with a cloud provider? Run the container locally, record a two-minute demo, and explain in the README how you would deploy it. It's a good option, and far better than skipping this step.

## You're ready when

- [ ] Someone else can open it, or watch it work
- [ ] You can release a change without thinking about it
- [ ] You found a problem by reading logs
- [ ] You know what it costs each month, and how to turn it off

## For your portfolio

Put the live link or the demo at the top of the README. Write about the first thing that failed and how you found it. Everyone has deployed something that broke, and explaining it well shows experience.

If your project holds personal data, don't make it public. Deploy a version with sample data.

## Skip for now

- **Kubernetes.** Learn it when a job needs it. One small service doesn't
- **Several clouds at once**
- **Complete infrastructure as code.** Written instructions are enough for now

I would actually go as far as not recommending Kubernetes at all until absolutely necessary. 

---

**Next:** [Step 8: Go deep and get hired](08-go-deep.md)
