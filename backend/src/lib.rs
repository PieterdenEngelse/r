//! r backend.
//!
//! Serves a JSON API under /api and the Dioxus bundle on every other path.

pub mod api;
pub mod config;
pub mod envfile;
pub mod install;
pub mod rstudio_server;
pub mod settings;
