//! Small multiplicative hasher (FxHash-style) for integer keys built from mesh
//! data. SipHash, `HashMap`'s default, dominated the cost of the weld and face
//! maps; the keys here are not attacker-chosen in any way that matters.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hash, Hasher};

#[derive(Default, Clone, Copy)]
pub struct FxHasher(u64);

const SEED: u64 = 0x51_7c_c1_b7_27_22_0a_95;

impl FxHasher {
    #[inline]
    fn add(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(SEED);
    }
}

impl Hasher for FxHasher {
    /// hashbrown keeps only the low `usize` bits, i.e. 32 on wasm32, and the low
    /// half of a product depends only on the low half of its input: without the
    /// rotation every packed `lo << 32 | hi` key with the same `hi` collides.
    /// Small sequential ids stay collision-free.
    #[inline]
    fn finish(&self) -> u64 {
        self.0.rotate_left(26)
    }
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let mut chunks = bytes.chunks_exact(8);
        for c in &mut chunks {
            self.add(u64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]));
        }
        let rest = chunks.remainder();
        if rest.len() >= 4 {
            self.add(u32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]) as u64);
            for &b in &rest[4..] {
                self.add(b as u64);
            }
        } else {
            for &b in rest {
                self.add(b as u64);
            }
        }
    }
    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.add(i as u64);
    }
    #[inline]
    fn write_i32(&mut self, i: i32) {
        self.add(i as u32 as u64);
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }
    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }
}

pub type FxBuild = BuildHasherDefault<FxHasher>;
pub type FxHashMap<K, V> = HashMap<K, V, FxBuild>;
pub type FxHashSet<K> = HashSet<K, FxBuild>;

/// Fx with a murmur3 `fmix64` finaliser. The weld keys are the bit patterns of
/// rounded doubles, whose low mantissa bits are mostly zero; plain Fx leaves
/// that structure in the bucket bits and the probe sequences collapse (the
/// weld ran 3x slower than the TypeScript `Map` before this).
#[derive(Default, Clone, Copy)]
pub struct FxMixHasher(FxHasher);

impl Hasher for FxMixHasher {
    #[inline]
    fn finish(&self) -> u64 {
        let mut h = self.0 .0;
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^= h >> 33;
        h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        h ^ (h >> 33)
    }
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        self.0.write(bytes)
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.0.write_u64(i)
    }
}

pub type FxMixHashMap<K, V> = HashMap<K, V, BuildHasherDefault<FxMixHasher>>;

/// Three integers as one map key, hashed word by word. The standard array hash
/// adds a length and goes through the byte path instead.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Triple<T>(pub [T; 3]);

impl<T: Copy + Into<u64>> Hash for Triple<T> {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        for v in self.0 {
            state.write_u64(v.into());
        }
    }
}

/// Node-id to 0-based index lookup. Dense id spaces (the common 1..N Kratos
/// case) use a direct table; sparse/negative ids fall back to an FxHashMap.
/// Duplicate ids follow Map insertion semantics: the last row wins.
pub enum NodeIndex {
    Dense { min: i32, table: Vec<u32> },
    Sparse(FxHashMap<i32, u32>),
}

impl NodeIndex {
    pub fn new(ids: &[i32]) -> Self {
        if ids.is_empty() {
            return NodeIndex::Sparse(FxHashMap::with_capacity_and_hasher(0, Default::default()));
        }
        let mut min = i32::MAX;
        let mut max = i32::MIN;
        for &id in ids {
            if id < min { min = id; }
            if id > max { max = id; }
        }
        let span = (max as i64 - min as i64 + 1) as u64;
        if span <= (ids.len() as u64).saturating_mul(2).saturating_add(16) {
            let mut table = vec![u32::MAX; span as usize];
            for (i, &id) in ids.iter().enumerate() {
                table[(id as i64 - min as i64) as usize] = i as u32;
            }
            NodeIndex::Dense { min, table }
        } else {
            let mut map = FxHashMap::with_capacity_and_hasher(ids.len(), Default::default());
            for (i, &id) in ids.iter().enumerate() {
                map.insert(id, i as u32);
            }
            NodeIndex::Sparse(map)
        }
    }

    /// `get` as an array position.
    #[inline]
    pub fn at(&self, id: i32) -> Option<usize> {
        self.get(id).map(|i| i as usize)
    }

    #[inline]
    pub fn contains(&self, id: i32) -> bool {
        self.get(id).is_some()
    }

    #[inline]
    pub fn get(&self, id: i32) -> Option<u32> {
        match self {
            NodeIndex::Dense { min, table } => {
                let rel = id as i64 - *min as i64;
                if rel < 0 || rel as usize >= table.len() {
                    return None;
                }
                let v = table[rel as usize];
                if v == u32::MAX { None } else { Some(v) }
            }
            NodeIndex::Sparse(map) => map.get(&id).copied(),
        }
    }
}

/// Values by id, filled one at a time. Ids up to [`IdMap::DENSE`] use a table,
/// any others a hash map.
pub struct IdMap<T> {
    table: Vec<Option<T>>,
    others: FxHashMap<i32, T>,
}

impl<T> Default for IdMap<T> {
    fn default() -> Self {
        IdMap { table: Vec::new(), others: FxHashMap::default() }
    }
}

impl<T: Copy> IdMap<T> {
    /// The largest id kept in the table, which bounds its size.
    pub const DENSE: i32 = 1 << 20;

    /// Replaces any earlier value.
    pub fn insert(&mut self, id: i32, value: T) {
        if (0..=Self::DENSE).contains(&id) {
            let at = id as usize;
            if at >= self.table.len() {
                self.table.resize(at + 1, None);
            }
            self.table[at] = Some(value);
        } else {
            self.others.insert(id, value);
        }
    }

    #[inline]
    pub fn get(&self, id: i32) -> Option<T> {
        if (0..=Self::DENSE).contains(&id) {
            self.table.get(id as usize).copied().flatten()
        } else {
            self.others.get(&id).copied()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::Hash;

    fn low32<K: Hash>(k: K) -> u32 {
        let mut h = FxHasher::default();
        k.hash(&mut h);
        h.finish() as u32
    }

    /// What wasm32 sees of the hash must still tell packed keys apart.
    #[test]
    fn packed_edge_keys_keep_distinct_low_bits() {
        let mut seen = HashSet::new();
        for lo in 0u64..200 {
            for hi in 0u64..200 {
                seen.insert(low32((lo << 32) | hi));
            }
        }
        assert!(seen.len() > 39_900, "{} of 40000 distinct", seen.len());
    }

    #[test]
    fn id_map_keeps_the_last_value() {
        let mut m = IdMap::default();
        for (id, v) in [(4, 1), (-1, 2), (i32::MAX, 3), (4, 5)] {
            m.insert(id, v);
        }
        assert_eq!([4, -1, i32::MAX, 3, 5, -2].map(|id| m.get(id)), [Some(5), Some(2), Some(3), None, None, None]);
    }

    #[test]
    fn node_index_dense_and_sparse_agree() {
        let dense = NodeIndex::new(&[5, 3, 4, 5]);
        assert!(matches!(dense, NodeIndex::Dense { .. }));
        assert_eq!((dense.at(5), dense.at(3), dense.at(9)), (Some(3), Some(1), None));
        let sparse = NodeIndex::new(&[-7, 1_000_000, -7]);
        assert!(matches!(sparse, NodeIndex::Sparse(_)));
        assert_eq!((sparse.at(-7), sparse.at(1_000_000), sparse.contains(0)), (Some(2), Some(1), false));
    }
}
