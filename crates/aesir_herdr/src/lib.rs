//! Wrapper around the bundled `herdr` CLI: names, arguments, parsing, locating.

pub mod args;
mod error;
mod locate;
mod name;
mod parse;

pub use error::HerdrError;
pub use locate::locate_bundled_herdr;
pub use name::agent_name_for;
pub use parse::{parse_server_running, parse_version, parse_workspace_create};

/// Herdr session used for every call; Aesir never touches the default session.
pub const SESSION: &str = "aesir";
