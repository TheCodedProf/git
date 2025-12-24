#[derive(Debug, Clone)]
pub struct ReftableBuf {
    pub data: Vec<u8>,
    pub len: usize,
}

impl ReftableBuf {
    pub fn new() -> Self {
        Self {
            data: Vec::new(),
            len: 0,
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            data: Vec::with_capacity(capacity),
            len: 0,
        }
    }

    pub fn clear(&mut self) {
        self.data.clear();
        self.len = 0;
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.data[..self.len]
    }
}

impl Default for ReftableBuf {
    fn default() -> Self {
        Self::new()
    }
}

pub fn binsearch<F>(sz: usize, mut f: F) -> usize
where
    F: FnMut(usize) -> Result<bool, String>,
{
    todo!()
}

pub fn names_length(names: &[&str]) -> usize {
    todo!()
}

pub fn parse_names(buf: &str) -> Result<Vec<String>, String> {
    todo!()
}

pub fn common_prefix_size(a: &ReftableBuf, b: &ReftableBuf) -> usize {
    todo!()
}

pub enum HashAlgorithm {
    Sha1 = 89,
    Sha256 = 247,
}

pub fn hash_size(id: HashAlgorithm) -> u32 {
    todo!()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReftableHash {
    ReftableHashSha1 = 89,
    ReftableHashSha256 = 247,
}
