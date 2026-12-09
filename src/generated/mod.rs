pub(crate) mod general_ci;
pub(crate) mod uca400;
pub(crate) mod uca900;

/// Primary weights of single code points, stored as flat arrays.
///
/// `keys` is sorted, and the weights of `keys[i]` are
/// `weights[offsets[i]..offsets[i + 1]]`. Entries hold no pointers, so loading
/// a table needs no per-entry relocation.
pub(crate) struct WeightTable<K: 'static> {
    pub(crate) keys: &'static [K],
    pub(crate) offsets: &'static [u16],
    pub(crate) weights: &'static [u16],
}

impl<K: Ord> WeightTable<K> {
    pub(crate) fn get(&self, key: K) -> Option<&'static [u16]> {
        let index = self.keys.binary_search(&key).ok()?;
        let start = usize::from(self.offsets[index]);
        let end = usize::from(self.offsets[index + 1]);
        Some(&self.weights[start..end])
    }
}
