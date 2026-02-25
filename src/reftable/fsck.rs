use crate::reftable::reftable_table::ReftableTable;

#[derive(Debug)]
pub enum ReftableFsckError {
    TableName(String),
    MaxValue,
}

impl std::fmt::Display for ReftableFsckError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ReftableFsckError::TableName(name) => {
                write!(f, "Invalid reftable table name: {}", name)
            }
            ReftableFsckError::MaxValue => write!(f, "Maximum value exceeded"),
        }
    }
}

impl std::error::Error for ReftableFsckError {}

pub struct ReftableFsckInfo {
    pub msg: String,
    pub path: String,
    pub error: ReftableFsckError,
}

pub fn table_has_valid_name(name: &str) -> bool {
    return name
        .split('-')
        .map(|s| i64::from_str_radix(s, 16).is_ok())
        .reduce(|a, b| a && b)
        .unwrap_or(false)
        && (name.ends_with(".ref") || name.ends_with(".log"));
}

pub fn table_check_name(table: &ReftableTable) -> Result<(), ReftableFsckError> {
    if !table_has_valid_name(&table.name) {
        Err(ReftableFsckError::TableName(table.name.clone()))
    } else {
        Ok(())
    }
}

pub fn table_checks<T>(table: &ReftableTable) -> Result<(), String>
where
    T: FnMut(&ReftableFsckInfo) + Clone,
{
    let table_check_fns = vec![table_check_name];

    for check_fn in table_check_fns {
        match check_fn(table) {
            Ok(()) => {}
            Err(err) => {
                return Err(err.to_string());
            }
        }
    }
    Ok(())
}

pub fn reftable_fsck_check(stack: &ReftableStack) -> Result<(), String> {
    for table in stack.tables {
        table_checks(table)?;
    }
    Ok(())
}
