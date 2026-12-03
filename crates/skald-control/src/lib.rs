//! The `skald` command line and the local socket it talks to the running Skald over (docs/design.md,
//! Command line): a Unix socket on macOS and Linux, a named pipe on Windows.
//!
//! - **The app** binds a [`Server`] at [`Paths::socket`](skald_core::paths::Paths::socket) and serves it
//!   with its own [`Skald`]. Only the user can open the socket.
//! - **The binary** calls [`run`] when it is given a command. The command goes over the socket when
//!   Skald is running, so Skald applies a change at once; otherwise it is carried out here, on the
//!   configuration file and the state file, with the binary's [`Machine`] for what the files cannot say.
//!
//! Either way the command is carried out by the same code on top of [`Skald`], so it answers the same,
//! and `--json` prints the same object, whether Skald runs or not. The app writes a change the same way
//! through [`Offline`] while its loop has not started, as in the first-run window.
//!
//! `skald mcp` serves the same commands as MCP tools over standard input and output ([`mcp`]), and
//! `skald skill install` writes the Claude skill that teaches an agent to use them ([`skill`]), which the
//! settings window's Agenter tab also installs.

mod cli;
mod commands;
pub mod mcp;
mod offline;
pub mod protocol;
mod skald;
pub mod skill;
#[cfg(unix)]
mod socket;
// The same server and client over a named pipe.
#[cfg(windows)]
#[path = "windows.rs"]
mod socket;

pub use cli::{run, run_with};
pub use offline::Offline;
pub use protocol::{Error, ErrorCode, Request};
pub use skald::{Machine, Microphones, Model, Skald, TakeCommand, Took, Transcribed};
#[cfg(any(unix, windows))]
pub use socket::{BindError, Client, Server, Serving};
