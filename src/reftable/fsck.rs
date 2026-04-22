use std::os::raw::{c_char, c_longlong};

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

impl Into<c_longlong> for ReftableFsckError {
    fn into(self) -> c_longlong {
        match self {
            ReftableFsckError::TableName(_) => 1,
            ReftableFsckError::MaxValue => 2,
        }
    }
}

impl std::error::Error for ReftableFsckError {}

pub struct ReftableFsckInfo {
    pub msg: String,
    pub path: String,
    pub error: ReftableFsckError,
}

#[no_mangle]
pub unsafe extern "C" fn table_has_valid_name_c(name: *const c_char) -> bool {
    if name.is_null() {
        return false;
    }
    let c_str = unsafe { std::ffi::CStr::from_ptr(name) };
    match c_str.to_str() {
        Ok(s) => table_has_valid_name(s),
        Err(_) => false,
    }
}

pub fn table_has_valid_name(name: &str) -> bool {
    return name
        .split('-')
        .map(|s| match s.strip_prefix("0x") {
            Some(hex) => i64::from_str_radix(hex, 16).is_ok(),
            None => i64::from_str_radix(s, 16).is_ok(),
        })
        .reduce(|a, b| a && b)
        .unwrap_or(false)
        && (name.ends_with(".ref") || name.ends_with(".log"));
}

// Non trivial to fully implement as it would require a create_new_reftable function exposed to C or similar due to use of Boxes & traits.
#[no_mangle]
pub unsafe extern "C" fn table_check_name_c(table: *const ReftableTable) -> c_longlong {
    if table.is_null() {
        return -1;
    }

    let table = unsafe { &*table };

    match table_check_name(table) {
        Ok(()) => 0,
        Err(_) => -2,
    }
}

pub fn table_check_name(table: &ReftableTable) -> Result<(), ReftableFsckError> {
    if !table_has_valid_name(&table.name) {
        Err(ReftableFsckError::TableName(table.name.clone()))
    } else {
        Ok(())
    }
}

#[no_mangle] // TODO: finish
pub unsafe extern "C" fn table_checks_c(stack: *const ReftableStack) -> c_longlong {
    if stack.is_null() {
        return -1;
    }

    let stack = unsafe { &*stack };

    let checks = stack.tables.map(|table| match table_checks(table) {
        Ok(()) => 0,
        Err(_) => -3,
    });

    return 0;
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
