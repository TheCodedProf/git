use crate::reftable::iter::{ReftableIteratorVtable, Void};

pub struct ReftableIterator<'a, 'b> {
    pub ops: &'a dyn ReftableIteratorVtable,
    pub iter_arg: &'b Void,
}
