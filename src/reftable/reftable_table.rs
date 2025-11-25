pub struct ReftableTable {
    pub name: String,
    pub source: ReftableBlockSource,
    pub size: u64,
    pub hash_id: ReftableHash,
    pub block_size: u32,
    pub min_update_index: u64,
    pub max_update_index: u64,
    pub object_id_len: i32, // TODO: is this the right integer size? (originally was int)
    pub version: i32,       // TODO: is this the right integer size? (originally was int)
    pub ref_offsets: ReftableTableOffsets,
    pub obj_offsets: ReftableTableOffsets,
    pub log_offsets: ReftableTableOffsets,
}
