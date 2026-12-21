//! Wrapper around the bundled `herdr` CLI: names, arguments, parsing, locating.

pub mod args;
mod client;
mod error;
mod locate;
mod name;
mod parse;
mod runner;

pub use client::{
    agents_tab_command, posix_agents_command, powershell_agents_command, write_offline_config,
    Herdr, MISSING_NOTICE, OFFLINE_CONFIG,
};
pub use error::HerdrError;
pub use locate::locate_bundled_herdr;
pub use name::agent_name_for;
pub use parse::{parse_server_running, parse_version, parse_workspace_create};
pub use runner::{CommandOutput, Runner, SystemRunner, CALL_TIMEOUT};

/// Herdr session used for every call; Aesir never touches the default session.
pub const SESSION: &str = "aesir";
