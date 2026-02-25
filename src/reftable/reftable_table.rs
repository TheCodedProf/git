use crate::reftable::{
    block::ReftableBlock, blocksource::ReftableBlockSource, iter::Void,
    reftable_basics::ReftableHash, reftable_iterator::ReftableIterator,
};

pub struct ReftableTableOffsets {
    pub is_present: i16,
    pub offset: u64,
    index_offset: u64,
}

pub struct ReftableTable {
    pub name: String,
    pub source: ReftableBlockSource,
    pub size: u64,
    pub hash_id: ReftableHash,
    pub block_size: u32,
    pub min_update_index: u64,
    pub max_update_index: u64,
    pub object_id_len: i16,
    pub version: i16,
    pub ref_offsets: ReftableTableOffsets,
    pub obj_offsets: ReftableTableOffsets,
    pub log_offsets: ReftableTableOffsets,
}

pub fn reftabe_table_new(out: &&ReftableTable, src: &ReftableBlockSource, name: &str) -> i16 {
    todo!();
}

pub fn reftable_table_incref(table: &ReftableTable) {
    todo!();
}

pub fn reftable_table_decref(table: &ReftableTable) {
    todo!();
}

pub fn reftable_table_init_ref_iterator(t: &ReftableTable, it: &ReftableIterator) -> i16 {
    todo!();
}

pub fn reftable_table_init_log_iterator(t: &ReftableTable, it: &ReftableIterator) -> i16 {
    todo!();
}

pub fn reftable_table_hash_id(t: &ReftableTable) -> ReftableHash {
    t.hash_id
}

pub fn reftable_table_refs_for(t: &ReftableTable, it: &ReftableIterator, oid: &u8) -> i16 {
    todo!();
}

pub fn reftable_table_max_update_index(t: &ReftableTable) -> u64 {
    todo!();
}

pub fn reftable_table_min_update_index(t: &ReftableTable) -> u64 {
    todo!();
}

pub struct ReftableTableIterator<'a> {
    iter_arg: &'a Void,
}

pub fn reftable_table_iterator_init(it: &ReftableTableIterator, t: &ReftableTable) -> i16 {
    todo!();
}

pub fn reftable_table_iterator_release(it: &ReftableTableIterator) {
    todo!();
}

pub fn reftable_table_iterator_next(it: &ReftableTableIterator, out: &&ReftableBlock) -> i16 {
    todo!();
}
