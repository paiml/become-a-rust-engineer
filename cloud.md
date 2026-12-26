# Cloud

Free material for running Rust on Azure, AWS and Google Cloud. Use it with [step 7](path/07-deploy.md).

## Before you deploy anything

> [!WARNING]
> Reading documentation is free. Running what it describes can cost money, even when the tutorial doesn't say so.

- Read the free tier page for your cloud: [Azure](https://azure.microsoft.com/en-us/pricing/purchase-options/azure-account), [AWS](https://aws.amazon.com/free/) or [Google Cloud](https://cloud.google.com/free). They all have limits, and some parts expire
- Create a **budget alert** first. An alert tells you about the spending. It doesn't always stop it
- Put everything for one experiment **in one place** (a resource group in Azure, a project in Google Cloud), so you can delete it all at once. In AWS, tag what you create and keep a list
- Watch what charges while idle: databases, container registries, load balancers and virtual machines are the usual surprises
- **Delete it the same day** if you were only practicing

## Which one?

Pick the one used by the companies where you want to work. If you don't know:

- **You have a container and want a link:** Google Cloud Run is straightforward, but AWS works well too.
- **You want small functions that run on demand:** AWS Lambda because Rust has excellent support there
- **What your company already uses one:** Always a solid choice!

You really only need one. The patterns and ideas should mostly apply to all of them

## Azure

| Resource | Use it for |
|---|---|
| [Rust on Azure](https://learn.microsoft.com/en-us/azure/developer/rust/) | The official starting point, with the SDK |
| [Azure Container Apps](https://learn.microsoft.com/en-us/azure/container-apps/containerapp-up) (`may cost money`) | Going from your code to a running container. It can create a container registry for you, which is billed too |
| [rust-distroless-azure](https://github.com/alfredodeza/rust-distroless-azure) (ours, `may cost money`) | A complete example with GitHub Actions |
| [rust-azure-function](https://github.com/alfredodeza/rust-azure-function) (ours, `may cost money`) | Rust in Azure Functions |

**Clean up:** Always delete the resource group (collection of services), and check that the registry and everything else went with it.

## AWS

| Resource | Use it for |
|---|---|
| [Lambda functions with Rust](https://docs.aws.amazon.com/lambda/latest/dg/lambda-rust.html) (`may cost money`) | The official guide |
| [Cargo Lambda](https://www.cargo-lambda.info/) | Building, testing locally and deploying functions. A lot of it works without an AWS account |
| [AWS SDK for Rust](https://docs.aws.amazon.com/sdk-for-rust/latest/dg/welcome.html) | Using S3, DynamoDB and other services from your code |


**Clean up:** delete the function, its logs, and the role that was created for it.

## Google Cloud

| Resource | Use it for |
|---|---|
| [Rust on Google Cloud](https://docs.cloud.google.com/rust/docs) | The official starting point, with the client libraries |
| [Cloud Run quickstart for any language](https://docs.cloud.google.com/run/docs/quickstarts/build-and-deploy/deploy-service-other-languages) (`may cost money`) | Deploying a container and getting a public link |

**Clean up:** delete the project. That should remove the service and the stored images together, but double check always

## A note on our examples

Our Azure examples are from 2023. The ideas still apply, but update the Rust version, the base images and the dependencies before you use them for your own project.

---

**Back to:** [step 7](path/07-deploy.md) · [the path](README.md#the-8-steps)
