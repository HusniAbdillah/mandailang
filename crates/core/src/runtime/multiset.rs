//! A set in which an item may stand more than once.

use std::collections::BTreeMap;

use super::value::Key;

/// How often each item stands in it, in the order of the items.
#[derive(Default, PartialEq)]
pub struct Counts {
    counts: BTreeMap<Key, usize>,
    len: usize,
}

impl Counts {
    /// With repetitions.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn count(&self, item: &Key) -> usize {
        self.counts.get(item).copied().unwrap_or(0)
    }

    pub fn insert(&mut self, item: Key) {
        *self.counts.entry(item).or_default() += 1;
        self.len += 1;
    }

    /// Takes one away; tells whether there was one.
    pub fn remove(&mut self, item: &Key) -> bool {
        let Some(count) = self.counts.get_mut(item) else {
            return false;
        };
        *count -= 1;
        if *count == 0 {
            self.counts.remove(item);
        }
        self.len -= 1;
        true
    }

    /// Every item as often as it stands in it.
    pub fn iter(&self) -> impl Iterator<Item = &Key> {
        self.counts
            .iter()
            .flat_map(|(item, count)| std::iter::repeat_n(item, *count))
    }

    pub fn first(&self) -> Option<&Key> {
        self.counts.first_key_value().map(|(item, _)| item)
    }

    pub fn last(&self) -> Option<&Key> {
        self.counts.last_key_value().map(|(item, _)| item)
    }

    /// The largest item that is not above `value`.
    pub fn below(&self, value: Key) -> Option<&Key> {
        self.counts.range(..=value).next_back().map(|(k, _)| k)
    }

    /// The smallest item that is not below `value`.
    pub fn above(&self, value: Key) -> Option<&Key> {
        self.counts.range(value..).next().map(|(k, _)| k)
    }
}

/// The items are immutable, so both may share them.
impl Clone for Counts {
    fn clone(&self) -> Self {
        let counts = self.counts.iter();
        Counts {
            counts: counts.map(|(k, n)| (Key(k.0.clone()), *n)).collect(),
            len: self.len,
        }
    }
}

impl FromIterator<Key> for Counts {
    fn from_iter<I: IntoIterator<Item = Key>>(items: I) -> Self {
        let mut counts = Counts::default();
        items.into_iter().for_each(|item| counts.insert(item));
        counts
    }
}
