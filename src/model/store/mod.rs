//! Database connections, schema, and development seed data for the model layer.

// region:    --- Modules

mod db;
mod dev_seed_db;

pub(in crate::model) use db::{BlockingDb, Db};
pub use dev_seed_db::*;

pub(in crate::model) const SCHEMA: &str = include_str!("schema.sql");

// endregion: --- Modules
