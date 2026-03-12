//! sshl - SSH Lazy: A high-performance TUI-based SSH connection manager.
//!
//! sshl acts as an intelligent, Vim-inspired wrapper for the native
//! `~/.ssh/config` file, providing fuzzy search,
//! history tracking, and GitHub Gist sync.

pub mod app;
pub mod cli;
pub mod clipboard;
pub mod search;
pub mod ssh;
pub mod storage;
pub mod sync;
pub mod ui;
pub mod utils;
