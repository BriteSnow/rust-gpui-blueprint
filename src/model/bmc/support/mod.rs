//! Shared database and field-preparation helpers for model components.

// region:    --- Modules

mod crud_fns;
mod db_bmc;
mod prep_fields;

pub(super) use crud_fns::{WriteField, create, update, update_returning};
pub(super) use db_bmc::DbBmc;

// endregion: --- Modules
