pub struct ReftableBlockData {
    data: Vec<u8>,
    source: ReftableBlockSource,
}

impl AsRef<[u8]> for ReftableBlockData {
    fn as_ref(&self) -> &[u8] {
        &self.data
    }
}

pub trait ReftableBlockSourceOps {
    fn size(&self) -> u64;
    fn read_block(&self, offset: u64, size: u32) -> Result<Vec<u8>, String>;
    fn release_block(&self, data: &ReftableBlockData) -> Result<(), String>;
    fn close(&mut self) -> Result<(), String>;
}

pub struct ReftableBlockSource {
    ops: Box<dyn ReftableBlockSourceOps>,
}
