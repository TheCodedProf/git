use crate::reftable::reftable_basics::ReftableBuf;

pub const REFTABLE_HASH_SIZE_MAX: usize = 32;
pub const REFTABLE_HASH_SIZE_SHA1: usize = 20;
pub const REFTABLE_HASH_SIZE_SHA256: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefValueType {
    Deletion = 0x0,
    Val1 = 0x1,
    Val2 = 0x2,
    SymRef = 0x3,
}

impl std::convert::TryFrom<u8> for RefValueType {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, String> {
        match value {
            0x0 => Ok(RefValueType::Deletion),
            0x1 => Ok(RefValueType::Val1),
            0x2 => Ok(RefValueType::Val2),
            0x3 => Ok(RefValueType::SymRef),
            _ => Err(format!("Unknown ref value type: {value}")),
        }
    }
}

#[derive(Debug, Clone)]
pub enum RefValue {
    Val1([u8; REFTABLE_HASH_SIZE_MAX]),
    Val2 {
        value: [u8; REFTABLE_HASH_SIZE_MAX],
        target_value: [u8; REFTABLE_HASH_SIZE_MAX],
    },
    SymRef(String),
}

#[derive(Debug, Clone)]
pub struct ReftableRefRecord {
    pub refname: String,
    pub update_index: u64,
    pub value: Option<RefValue>,
}

impl ReftableRefRecord {
    pub fn equals(&self, other: &ReftableRefRecord, hash_size: u32) -> bool {
        todo!()
    }
}

impl PartialEq for ReftableRefRecord {
    fn eq(&self, other: &ReftableRefRecord) -> bool {
        self.equals(other, REFTABLE_HASH_SIZE_MAX as u32)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogValueType {
    Deletion = 0x0,
    Update = 0x1,
}

impl std::convert::TryFrom<u8> for LogValueType {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, String> {
        match value {
            0x0 => Ok(LogValueType::Deletion),
            0x1 => Ok(LogValueType::Update),
            _ => Err(format!("Unknown log value type: {value}")),
        }
    }
}

#[derive(Debug, Clone)]
pub struct LogUpdate {
    pub new_hash: [u8; REFTABLE_HASH_SIZE_MAX],
    pub old_hash: [u8; REFTABLE_HASH_SIZE_MAX],
    pub name: String,
    pub email: String,
    pub time: u64,
    pub tz_offset: i16,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct ReftableLogRecord {
    pub refname: String,
    pub update_index: u64,
    pub value: Option<LogUpdate>,
}

impl ReftableLogRecord {
    pub fn equals(&self, other: &ReftableLogRecord, hash_size: u32) -> bool {
        todo!()
    }
}

impl PartialEq for ReftableLogRecord {
    fn eq(&self, other: &ReftableLogRecord) -> bool {
        self.equals(other, REFTABLE_HASH_SIZE_MAX as u32)
    }
}

#[derive(Debug, Clone)]
pub struct ReftableObjRecord {
    pub hash_prefix: Vec<u8>,
    pub offsets: Vec<u64>,
}

impl PartialEq for ReftableObjRecord {
    fn eq(&self, other: &Self) -> bool {
        self.hash_prefix == other.hash_prefix && self.offsets == other.offsets
    }
}

#[derive(Debug, Clone)]
pub struct ReftableIndexRecord {
    pub offset: u64,
    pub last_key: ReftableBuf,
}

impl PartialEq for ReftableIndexRecord {
    fn eq(&self, other: &Self) -> bool {
        self.offset == other.offset && self.last_key.as_slice() == other.last_key.as_slice()
    }
}

#[derive(Debug, Clone)]
pub enum ReftableRecord {
    Ref(ReftableRefRecord),
    Log(ReftableLogRecord),
    Obj(ReftableObjRecord),
    Index(ReftableIndexRecord),
}

impl PartialEq for ReftableRecord {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ReftableRecord::Ref(a), ReftableRecord::Ref(b)) => a == b,
            (ReftableRecord::Log(a), ReftableRecord::Log(b)) => a == b,
            (ReftableRecord::Obj(a), ReftableRecord::Obj(b)) => a == b,
            (ReftableRecord::Index(a), ReftableRecord::Index(b)) => a == b,
            _ => false,
        }
    }
}
