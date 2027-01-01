//! Fail if too many links point to our own paid content (see CONTRIBUTING.md).
//!
//! Standard library only, so CI builds it with plain `rustc` in about a second:
//!
//!     rustc scripts/check_paid_links.rs -o /tmp/check_paid_links && /tmp/check_paid_links
//!
//! Run it from the repository root, or pass the root as the first argument.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

const LIMIT: f64 = 0.20;

// Everything on ds500 counts as paid, except these free sections.
const FREE: &[&str] = &[
    "https://ds500.paiml.com/videos/",
    "https://ds500.paiml.com/guides/",
    "https://ds500.paiml.com/events/",
];
const PAID: &[&str] = &[
    "https://ds500.paiml.com/",
    "https://coursera.org/",
    "https://www.coursera.org/",
    // Books written by Alfredo
    "https://www.oreilly.com/library/view/practical-mlops/",
    "https://www.oreilly.com/library/view/python-for-devops/",
];
// Repositories under this prefix whose name contains "applied-program".
const PAID_REPOS: &str = "https://github.com/paiml/";

fn is_paid(link: &str) -> bool {
    let paid_repo = link.strip_prefix(PAID_REPOS).is_some_and(|rest| {
        let end = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-'))
            .unwrap_or(rest.len());
        rest[..end].contains("applied-program")
    });
    let paid = paid_repo || PAID.iter().any(|p| link.starts_with(p));
    paid && !FREE.iter().any(|f| link.starts_with(f))
}

/// Links written as `](http...)` in Markdown.
fn find_links(text: &str, links: &mut BTreeSet<String>) {
    let mut rest = text;
    while let Some(start) = rest.find("](") {
        rest = &rest[start + 2..];
        let Some(scheme) = ["https://", "http://"].iter().find(|s| rest.starts_with(**s)) else {
            continue;
        };
        let end = rest
            .find(|c: char| c == ')' || c.is_whitespace())
            .unwrap_or(rest.len());
        if end > scheme.len() && rest[end..].starts_with(')') {
            links.insert(rest[..end].to_string());
            rest = &rest[end + 1..];
        }
    }
}

fn markdown_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "md"))
        .collect()
}

fn main() -> ExitCode {
    let root = env::args().nth(1).unwrap_or_else(|| ".".into());
    let root = Path::new(&root);

    let mut links = BTreeSet::new();
    for page in markdown_files(root).into_iter().chain(markdown_files(&root.join("path"))) {
        match fs::read_to_string(&page) {
            Ok(text) => find_links(&text, &mut links),
            Err(err) => {
                eprintln!("Cannot read {}: {err}", page.display());
                return ExitCode::FAILURE;
            }
        }
    }

    if links.is_empty() {
        eprintln!("No links found");
        return ExitCode::FAILURE;
    }

    let paid: Vec<&String> = links.iter().filter(|l| is_paid(l)).collect();
    let share = paid.len() as f64 / links.len() as f64;
    println!(
        "{} of {} unique links are ours and paid ({:.0}%, limit {:.0}%)",
        paid.len(),
        links.len(),
        share * 100.0,
        LIMIT * 100.0
    );
    for link in paid {
        println!("  {link}");
    }

    if share > LIMIT {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
