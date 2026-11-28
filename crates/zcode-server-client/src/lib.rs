//! Client library for ZCode Source Server.
//!
//! This crate owns the vendor protocol (VQL + WebSocket RPC), server root
//! discovery, lifecycle and platform-specific primitives. The ACP adapter is
//! a separate crate that consumes this library.

pub mod config;
pub mod platform;
pub mod rpc;
pub mod server;
pub mod vql;

pub use config::{binary_path, resolve, Config};
pub use rpc::{Event, RpcError, ZcodeClient};
pub use server::{login, read_status, read_token, run_reaper, ServerGuard};
