//! The project's GitHub home, for the links xtask writes and the `gh` calls it makes.
//!
//! The repository is the harness's [`GITHUB_REPO`]. From 28 Nov to 1 Dec 2026 it lived at
//! [`LEGACY_REPO`], and records written then keep their links there on purpose, so the link tools
//! read a `blob|tree|raw/main/` URL at either home as one of this repository's own files.

use std::sync::LazyLock;

pub(crate) use uor_r4_harness::GITHUB_REPO;

/// Where the repository lived from 28 Nov 2026, while GitHub hid the UOR-Foundation organization,
/// until it moved back on 1 Dec 2026; kept as a mirror.
pub(crate) const LEGACY_REPO: &str = "R4-Laboratories/uor-r4";

/// `https://github.com/<GITHUB_REPO>`, without a trailing slash.
pub(crate) fn repo_url() -> String {
    format!("https://github.com/{GITHUB_REPO}")
}

/// The lowercased `github.com/<owner>/<name>/` heads of this repository: its home, then its
/// legacy home.
pub(crate) static REPO_HEADS: LazyLock<[String; 2]> = LazyLock::new(|| {
    [GITHUB_REPO, LEGACY_REPO].map(|r| format!("github.com/{}/", r.to_ascii_lowercase()))
});
