//! Hook receiver HTTP server, config installer, and ultra-fast CLI hook handlers.

pub mod cli_hook;
pub mod installer;
pub mod server;

pub const DEFAULT_AGENT_PORT: u16 = 23456;
pub const STATE_PATH: &str = "/agent-state";
pub const MAX_BODY_BYTES: usize = 8192;
