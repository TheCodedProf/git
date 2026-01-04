use crate::reftable::reftable_basics::ReftableWrappedHash;
use std::ffi::CString;

struct ReftableRefTagAndHash {
    value: ReftableWrappedHash,
    target_value: ReftableWrappedHash,
}

enum ReftableRefRecordValue {
    Deletion,                          // Tombstone to hide deletions from earlier tables
    Simple(ReftableWrappedHash),       // A simple ref
    TagAndHash(ReftableRefTagAndHash), // A tag, plus its peeled hash
    Symref(CString),                   // A symbolic reference
}

impl PartialEq<Self> for ReftableRefRecordValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Deletion, Self::Deletion) => true,
            (Self::Simple(self_hash), Self::Simple(other_hash)) => self_hash == other_hash,
            (Self::TagAndHash(self_value), Self::TagAndHash(other_value)) => {
                self_value.value == other_value.value
                    && self_value.target_value == other_value.target_value
            }
            (Self::Symref(self_ref), Self::Symref(other_ref)) => self_ref == other_ref,
            _ => false,
        }
    }
}

struct ReftableRefRecord {
    refname: CString,  // Name of the ref
    update_index: u64, // Logical timestamp at which this value is written
    value: ReftableRefRecordValue,
}

impl ReftableRefRecord {
    fn val1(&self) -> Option<&ReftableWrappedHash> {
        match &self.value {
            ReftableRefRecordValue::Simple(val1) => Some(val1),
            ReftableRefRecordValue::TagAndHash(union) => Some(&union.value),
            _ => None,
        }
    }
    fn val2(&self) -> Option<&ReftableWrappedHash> {
        match &self.value {
            ReftableRefRecordValue::TagAndHash(union) => Some(&union.target_value),
            _ => None,
        }
    }
    fn is_deletion() -> bool {
        todo!()
    }
}

impl PartialEq<Self> for ReftableRefRecord {
    fn eq(&self, other: &Self) -> bool {
        self.refname == other.refname
            && self.update_index == other.update_index
            && self.value == other.value
    }
}

struct ReftableLogUpdate {
    new_hash: ReftableWrappedHash,
    old_hash: ReftableWrappedHash,
    name: CString,
    email: CString,
    time: u64,
    tz_offset: i16,
    message: CString,
}

enum ReftableLogRecordValue {
    Deletion,
    Update(ReftableLogUpdate),
}

impl PartialEq<Self> for ReftableLogRecordValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Deletion, Self::Deletion) => true,
            (Self::Update(self_update), Self::Update(other_update)) => {
                self_update.name == other_update.name
                    && self_update.time == other_update.time
                    && self_update.tz_offset == other_update.tz_offset
                    && self_update.email == other_update.email
                    && self_update.message == other_update.message
                    && self_update.old_hash == other_update.old_hash
                    && self_update.new_hash == other_update.new_hash
            }
            _ => false,
        }
    }
}

struct ReftableLogRecord {
    refname: CString,
    update_index: u64,
    value: ReftableLogRecordValue,
}

impl ReftableLogRecord {
    fn is_deletion(&self) -> bool {
        match self.value {
            ReftableLogRecordValue::Deletion => true,
            ReftableLogRecordValue::Update(_) => false,
        }
    }
}

impl PartialEq<Self> for ReftableLogRecord {
    fn eq(&self, other: &Self) -> bool {
        return self.refname == other.refname
            && self.update_index == other.update_index
            && self.value == other.value;
    }
}
