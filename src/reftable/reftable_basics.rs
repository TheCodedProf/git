use std::ffi::{c_char, c_uchar};

/* A buffer that contains arbitrary byte slices. */
pub type ReftableBuf = Vec<c_char>;

/*
 * Hash functions understood by the reftable library. Note that the values are
 * arbitrary and somewhat random such that we can easily detect cases where the
 * hash hasn't been properly set up.
 */
pub enum ReftableHash {
    ReftableHashSha1 = 89,
    ReftableHashSha256 = 247,
}

const REFTABLE_HASH_SIZE_SHA1: usize = 20;
const REFTABLE_HASH_SIZE_SHA256: usize = 32;
const REFTABLE_HASH_SIZE_MAX: usize = REFTABLE_HASH_SIZE_SHA256;

pub struct ReftableWrappedHash {
    value: [c_uchar; REFTABLE_HASH_SIZE_MAX],
} // Wrapper created so we can implement things like PartialEq on this...

impl PartialEq<Self> for ReftableWrappedHash {
    fn eq(&self, other: &Self) -> bool {
        self.value.len() == other.value.len()
            && self
                .value
                .iter()
                .zip(other.value.iter())
                .all(|(self_byte, other_byte)| self_byte == other_byte)
    }
}

impl From<[c_uchar; REFTABLE_HASH_SIZE_MAX]> for ReftableWrappedHash {
    fn from(value: [c_uchar; REFTABLE_HASH_SIZE_MAX]) -> Self {
        ReftableWrappedHash { value }
    }
}

// FIXME: removed reftable_set_alloc ... used only for C memory management
