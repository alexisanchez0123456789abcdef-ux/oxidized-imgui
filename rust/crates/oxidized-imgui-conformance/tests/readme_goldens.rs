//! The port README's "Verified against the reference" table names, in its last column, the golden and
//! the test that backs each claim. Those names are the link between what the document says and what
//! the suite proves, so they are checked like code.
//!
//! A plain text marker does not work: the table cites goldens in three shapes (`golden `x``,
//! `goldens a, b`, and the bare name in backticks), so this reads the table **as a table** and looks
//! at its last column. Each snake_case name found there must be **either** a golden in
//! `tests/golden`, **or** a function declared in the crates, **or** a source file — which is what
//! catches a rename in the suite that the document still points at.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

fn repo_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn golden_directory() -> PathBuf {
    repo_path("tests/golden")
}

/// Every backticked token in the last column of every table row of the README.
fn where_column_tokens(readme: &str) -> BTreeSet<String> {
    let mut tokens = BTreeSet::new();
    for line in readme.lines() {
        let line = line.trim();
        if !line.starts_with('|') || line.starts_with("| ---") {
            continue;
        }
        // `| Area | Check | Where |` splits into ["", " Area ", " Check ", " Where ", ""].
        let cells: Vec<&str> = line.split('|').collect();
        if cells.len() < 4 {
            continue;
        }
        let where_cell = cells[cells.len() - 2];
        let mut rest = where_cell;
        while let Some(at) = rest.find('`') {
            rest = &rest[at + 1..];
            let Some(end) = rest.find('`') else { break };
            let token = &rest[..end];
            rest = &rest[end + 1..];
            if !token.is_empty() {
                tokens.insert(token.to_string());
            }
        }
    }
    tokens
}

/// Whether the token looks like a golden, a test function or a file: snake_case, no path or namespace.
fn looks_like_a_name(token: &str) -> bool {
    !token.contains("::")
        && !token.contains('.')
        && !token.contains('/')
        && token.contains('_')
        && token
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Every function name and every `.rs` file stem under the workspace.
fn workspace_names() -> (BTreeSet<String>, BTreeSet<String>) {
    let mut functions = BTreeSet::new();
    let mut files = BTreeSet::new();
    let mut pending = vec![repo_path("../..")];
    while let Some(directory) = pending.pop() {
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                // `target` holds generated sources that would only add noise.
                if path.file_name().and_then(|n| n.to_str()) != Some("target") {
                    pending.push(path);
                }
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                files.insert(stem.to_string());
            }
            let Ok(source) = fs::read_to_string(&path) else {
                continue;
            };
            let mut rest = source.as_str();
            // A test that lives in its own module is cited by the module name.
            let mut modules = source.as_str();
            while let Some(at) = modules.find("mod ") {
                modules = &modules[at + 4..];
                let end = modules
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .unwrap_or(modules.len());
                functions.insert(modules[..end].to_string());
                modules = &modules[end..];
            }
            while let Some(at) = rest.find("fn ") {
                rest = &rest[at + 3..];
                let end = rest
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .unwrap_or(rest.len());
                functions.insert(rest[..end].to_string());
                rest = &rest[end..];
            }
        }
    }
    (functions, files)
}

#[test]
fn the_table_names_a_useful_number_of_goldens() {
    let readme = fs::read_to_string(repo_path("../../README.md")).expect("the readme");
    let goldens: Vec<String> = where_column_tokens(&readme)
        .into_iter()
        .filter(|token| golden_directory().join(format!("{token}.txt")).exists())
        .collect();
    assert!(
        goldens.len() >= 20,
        "the where column should name at least twenty goldens, found {}: {goldens:?}",
        goldens.len()
    );
}

#[test]
fn every_name_in_the_where_column_exists() {
    let readme = fs::read_to_string(repo_path("../../README.md")).expect("the readme");
    let (functions, files) = workspace_names();
    let mut missing = Vec::new();
    for token in where_column_tokens(&readme) {
        if !looks_like_a_name(&token) {
            continue;
        }
        let is_golden = golden_directory().join(format!("{token}.txt")).exists();
        if !is_golden && !functions.contains(&token) && !files.contains(&token) {
            missing.push(token);
        }
    }
    assert!(
        missing.is_empty(),
        "the where column names goldens, functions and files that exist nowhere: {missing:?}"
    );
}
