use crate::reftable::{blocksource::ReftableBlockData, reftable_basics::ReftableBuf};
use libz_sys::z_stream;

pub struct BlockWriter {
    pub zstream: Box<z_stream>,
    pub compressed: Vec<u8>,

    pub block: Vec<u8>,
    pub block_size: u32,

    pub header_off: u32,

    pub restart_interval: u16,
    pub hash_size: u32,

    pub next: u32,
    pub restarts: Vec<u32>,
    pub restart_len: u32,
    pub restart_cap: u32,

    pub last_key: ReftableBuf,

    pub scratch: ReftableBuf,
    pub entries: i32,
}

pub struct BlockIter {
    pub next_off: u32,
    pub block: Vec<ReftableBlock>,

    pub last_key: ReftableBuf,
    pub scratch: ReftableBuf,
}

pub struct ReftableBlock {
    pub header_off: u32,

    pub block_data: ReftableBlockData,
    pub hash_size: usize,

    pub zstream: Box<z_stream>,
    pub uncompressed_data: Vec<u8>,

    pub restart_count: u16,
    pub restart_off: u32,

    pub full_block_size: u32,
    pub block_type: u8,
}

pub struct BlockReader {
    pub zstream: Box<z_stream>,
    pub uncompressed: Vec<u8>,
    pub uncompressed_len: usize,

    pub block: ReftableBlock,

    pub pos: usize,
}
