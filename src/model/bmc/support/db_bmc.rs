use crate::model::bmc::base::EntityType;

pub(in crate::model::bmc) trait DbBmc {
	type Entity;

	const TABLE: &'static str;
	const ENTITY_TYPE: EntityType;
}
