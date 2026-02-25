use crate::reftable::{
    block::{BlockIter, ReftableBlock},
    record::ReftableRecord,
    reftable_basics::ReftableBuf,
    reftable_iterator::ReftableIterator,
    reftable_table::ReftableTable,
};

pub trait ReftableIteratorVtable<T> {
    fn seek(&self, iter_arg: &T, want: &ReftableRecord) -> i16;
    fn next(&self, iter_arg: &T, rec: &ReftableRecord) -> i16;
    fn close(&self, iter_arg: &T);
}

pub fn iterator_seek<T>(it: &ReftableIterator<T>, want: &ReftableRecord) -> i16 {
    todo!();
}

pub fn iterator_next<T>(it: &ReftableIterator<T>, rec: &ReftableRecord) -> i16 {
    todo!();
}

pub fn iterator_set_empty<T>(it: &ReftableIterator<T>) {
    todo!();
}

pub struct FilteringRefIterator<'a> {
    pub oid: ReftableBuf,
    pub it: ReftableIterator<'a, 'a>,
}

// TODO: #define FILTERING_REF_ITERATOR_INIT directive

pub fn iterator_from_filtering_ref_iterator(it: &ReftableIterator, fri: &FilteringRefIterator) {
    todo!();
}

pub struct IndexedTableRefIter<'a> {
    pub table: &'a ReftableTable,
    pub oid: ReftableBuf,
    pub offsets: Vec<u64>,
    pub offset_idx: i16,
    pub offset_len: i16,
    pub block: ReftableBlock,
    pub cur: BlockIter,
    pub is_finished: i16,
}

// TODO: #define INDEXED_TABLE_REF_ITER_INIT directive

pub fn iterator_from_indexed_table_ref_iter(it: &ReftableIterator, itr: &IndexedTableRefIter) {
    todo!();
}

pub fn indexed_table_ref_iter_new(
    dest: &&IndexedTableRefIter,
    t: &ReftableTable,
    oid: &u8,
    oid_len: i16,
    offsets: &u64,
    offset_len: i16,
) -> i16 {
    todo!();
}
