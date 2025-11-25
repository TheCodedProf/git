use crate::reftable::reftable_table::ReftableTable;

pub enum ReftableFsckError {
    TableName,
    MaxValue,
}

pub struct ReftableFsckInfo {
    pub msg: String,
    pub path: String,
    pub error: ReftableFsckError,
}

pub fn table_has_valid_name(name: &str) -> bool {
    todo!()
}

pub fn table_check_name(table: &ReftableTable) -> Result<(), String> {
    todo!()
}

pub fn table_checks(table: &ReftableTable) -> Result<(), String> {
    todo!()
}

pub fn reftable_fsck_check(stack: &ReftableStack) -> Result<(), String> {
    todo!()
}
