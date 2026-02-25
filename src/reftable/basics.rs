use crate::reftable::{
    error::ReftableError,
    record::{REFTABLE_HASH_SIZE_SHA1, REFTABLE_HASH_SIZE_SHA256},
    reftable_basics::ReftableBuf,
};

pub fn binsearch<F, T>(sz: usize, mut f: F, args: &T) -> usize
where
    F: FnMut(usize, &T) -> Result<isize, String>,
{
    let mut lo = 0usize;
    let mut hi = sz;

    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        let ret = f(mid, args).unwrap();

        if ret < 0 {
            return sz;
        }

        if ret > 0 {
            hi = mid;
        } else {
            lo = mid;
        }
    }

    if lo != 0 {
        return hi;
    }

    return if f(0, args).unwrap() == 1 { 1 } else { 0 };
}

pub fn names_length(names: &[&str]) -> usize {
    names.len()
}

pub fn parse_names(buf: &str) -> Result<Vec<String>, ReftableError> {
    if !buf.ends_with('\n') {
        return Err(ReftableError::Format);
    }
    let mut names = buf
        .split('\n')
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .collect::<Vec<String>>();
    names.push(String::new());
    Ok(names)
}

pub fn names_equal(a: &[&str], b: &[&str]) -> bool {
    a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| a == b)
}

pub fn common_prefix_size(a: &ReftableBuf, b: &ReftableBuf) -> usize {
    let mut i = 0usize;
    while i < a.len() && i < b.len() && a[i] == b[i] {
        i += 1;
    }
    i
}

pub enum HashAlgorithm {
    Sha1 = 89,
    Sha256 = 247,
}

impl HashAlgorithm {
    pub fn size(&self) -> usize {
        match self {
            HashAlgorithm::Sha1 => REFTABLE_HASH_SIZE_SHA1,
            HashAlgorithm::Sha256 => REFTABLE_HASH_SIZE_SHA256,
        }
    }
}
