//! The release notes: `CHANGELOG.md` is what the release page and the app's popups show, so it leads with the
//! version the workspace builds.

use std::fs;

use semver::Version;

use crate::{root, verdict};

const UNRELEASED: &str = "## [Unreleased]";

fn heading(line: &str) -> Option<Version> {
    let (version, date) = line.strip_prefix("## [")?.split_once("] - ")?;
    let version = Version::parse(version).ok()?;
    (version.pre.is_empty() && version.build.is_empty() && is_date(date)).then_some(version)
}

fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10 && bytes.iter().enumerate().all(|(at, byte)| if matches!(at, 4 | 7) { *byte == b'-' } else { byte.is_ascii_digit() })
}

/// The workspace's version without a `-pre`: one section covers a version's pre-releases and its release.
fn workspace_version() -> &'static str {
    env!("CARGO_PKG_VERSION").split('-').next().unwrap()
}

fn changelog() -> String {
    fs::read_to_string(root().join("CHANGELOG.md")).expect("CHANGELOG.md at the root")
}

#[test]
fn the_changelog_leads_with_the_workspace_version() {
    let text = changelog();
    let newest = text.lines().find_map(heading).expect("a `## [x.y.z] - date` section");
    assert_eq!(newest.to_string(), workspace_version(), "CHANGELOG.md's newest section is not the version the workspace builds");
}

#[test]
fn every_changelog_heading_is_a_version_and_a_date_newest_first() {
    let text = changelog();
    let mut complaints = Vec::new();
    let mut last = None;
    for (at, line) in text.lines().filter(|line| line.starts_with("## ")).enumerate() {
        if at == 0 && line == UNRELEASED {
            continue;
        }
        let Some(version) = heading(line) else {
            complaints.push(format!("{line}: a section is `## [x.y.z] - YYYY-MM-DD`, or {UNRELEASED} on top"));
            continue;
        };
        if last.is_some_and(|last| last <= version) {
            complaints.push(format!("{line}: sections go newest first, each version once"));
        }
        last = Some(version);
    }
    verdict(complaints);
}
