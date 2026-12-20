#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! VCS facade: `gix` reader, hardened `git` writer, CoW worktrees, `PlainFolder` guard,
//! `.worktreeinclude` bootstrapper, and sequential `RefineryQueue`.

mod bootstrap;
mod git_writer;
mod gix_reader;
mod refinery;
mod types;

pub use bootstrap::{PlainFolderGuard, SafeWorktreeBootstrapRunner, WorkspaceKind};
pub use git_writer::{HardenedGitWriter, clone_worktree_cow};
pub use gix_reader::GixVcsReader;
pub use refinery::{InMemoryTasteDiffFeed, LocalRefineryQueue};
pub use types::*;
