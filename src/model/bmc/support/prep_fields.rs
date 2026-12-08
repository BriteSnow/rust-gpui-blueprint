use crate::model::{EpochUs, Id, Result};
use uuid::Uuid;

pub(super) fn create_fields() -> Result<(Id, EpochUs)> {
	Ok((Id::from(Uuid::now_v7()), EpochUs::now()?))
}
