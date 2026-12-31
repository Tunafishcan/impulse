//! Our releases: what a feed of them offers and a download checked against its digest; for Impulse itself also the swap
//! of the running executable, its removal from the PC and the sections of `CHANGELOG.md`. No GPUI: blocking calls, run off the UI thread.

mod admin;
mod changelog;
mod feed;
mod install;
mod remove;

pub use semver::Version;

pub use admin::{install, installing, keep, protected};
pub use changelog::{Section, base, sections};
pub use feed::{Channel, Check, Fetched, File, Limited, Listed, Release, ask, check, newer};
pub use install::{cleanup, download, restart, restart_elevated, restarted, swap};
pub use remove::{Removal, Remover, removal};

pub fn current() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).expect("the workspace version is semver")
}
