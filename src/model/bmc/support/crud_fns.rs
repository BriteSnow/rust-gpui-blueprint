use super::{DbBmc, prep_fields};
use crate::model::store::BlockingDb;
use crate::model::{EpochUs, Id, Result};
use rusqlite::types::FromSql;
use rusqlite::{ToSql, params_from_iter};

/// A trusted column name paired with a value to bind.
pub(in crate::model::bmc) type WriteField<'a> = (&'static str, &'a dyn ToSql);

pub(in crate::model::bmc) fn create<B: DbBmc>(db: &BlockingDb, fields: &[WriteField<'_>]) -> Result<Id> {
	// -- Managed Fields
	let (id, now) = prep_fields::create_fields()?;
	let managed: [WriteField<'_>; 3] = [("id", &id), ("ctime", &now), ("mtime", &now)];

	// -- Insert Statement and Bindings
	let (columns, values): (Vec<_>, Vec<_>) = managed.iter().chain(fields).copied().unzip();
	let placeholders = vec!["?"; values.len()].join(", ");
	let table = B::TABLE;
	let columns = columns.join(", ");
	let sql = format!("INSERT INTO {table} ({columns}) VALUES ({placeholders})");
	db.exec(sql, params_from_iter(values))?;
	Ok(id)
}

/// Returns the number of updated rows. An empty field list skips the write, including the `mtime` update.
pub(in crate::model::bmc) fn update<B: DbBmc>(db: &BlockingDb, id: Id, fields: &[WriteField<'_>]) -> Result<usize> {
	update_with::<B, _>(id, fields, |sql, values| {
		db.exec(sql, params_from_iter(values.iter().copied()))
	})
}

/// Returns the requested column value, or `None` if no row matches or the field list is empty.
///
/// `returning` must be a trusted column name because it is inserted directly into the SQL.
pub(in crate::model::bmc) fn update_returning<B: DbBmc, T: FromSql>(
	db: &BlockingDb,
	id: Id,
	fields: &[WriteField<'_>],
	returning: &'static str,
) -> Result<Option<T>> {
	update_with::<B, _>(id, fields, |sql, values| {
		db.exec_returning(format!("{sql} RETURNING {returning}"), params_from_iter(values.iter().copied()))
	})
}

// region:    --- Support

fn update_with<B: DbBmc, T: Default>(
	id: Id,
	fields: &[WriteField<'_>],
	write: impl FnOnce(&str, &[&dyn ToSql]) -> Result<T>,
) -> Result<T> {
	if fields.is_empty() {
		return Ok(T::default());
	}

	// -- Assignments and Bindings
	let mtime = EpochUs::now()?;
	let managed: [WriteField<'_>; 1] = [("mtime", &mtime)];
	let mut assignments = Vec::with_capacity(fields.len() + managed.len());
	let mut values = Vec::with_capacity(fields.len() + managed.len() + 1);
	for &(column, value) in fields.iter().chain(&managed) {
		assignments.push(format!("{column} = ?"));
		values.push(value);
	}
	values.push(&id);

	// -- Update Statement
	let table = B::TABLE;
	let assignments = assignments.join(", ");
	let sql = format!("UPDATE {table} SET {assignments} WHERE id = ?");
	write(&sql, &values)
}

// endregion: --- Support
