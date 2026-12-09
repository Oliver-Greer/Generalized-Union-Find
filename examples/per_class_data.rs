//! - Category: the terminal category, with external member counts in a wrapper.
//! - Arrows: the unique unit arrow.
//! - Pullback: the unique object with identity legs.
//! - Equalizer: always trivial.
//!
//! Background: [Willsey et al., egg (POPL 2021)](https://arxiv.org/abs/2004.03082).

use std::collections::HashMap;

use catuf::UnionFind;
use catuf::category::{Category, Equalizer, Limits, Pullback};
use catuf::types::{Contradiction, Id, Merge};

struct TrivialCategory;

impl Category for TrivialCategory {
    type Object = ();
    type Arrow = ();

    fn identity(&self, _: &()) {}
    fn compose(&self, _: &(), _: &()) {}
}

impl Limits for TrivialCategory {
    fn pullback(&self, _: &(), _: &(), _: &(), _: &()) -> Option<Pullback<(), ()>> {
        Some(Pullback::LeftIsLimit(()))
    }

    fn equalizer(&self, _: &(), _: &(), _: &()) -> Option<Equalizer<(), ()>> {
        Some(Equalizer::Trivial)
    }
}

#[derive(Debug, PartialEq, Eq)]
enum CountError {
    InvalidId(Id),
    Overflow,
    Contradiction(Contradiction),
}

struct CountedUnionFind {
    uf: UnionFind<TrivialCategory>,
    counts: HashMap<Id, u64>,
}

impl CountedUnionFind {
    fn new() -> Self {
        Self {
            uf: UnionFind::new(TrivialCategory),
            counts: HashMap::new(),
        }
    }

    fn makeset(&mut self) -> Id {
        let id = self.uf.makeset(());
        self.counts.insert(id, 1);
        id
    }

    fn validate(&self, id: Id) -> Result<(), CountError> {
        if usize::try_from(id.0).is_ok_and(|index| index < self.uf.len()) {
            Ok(())
        } else {
            Err(CountError::InvalidId(id))
        }
    }

    fn find(&mut self, id: Id) -> Result<Id, CountError> {
        self.validate(id)?;
        Ok(self.uf.find(id).1)
    }

    fn member_count(&mut self, id: Id) -> Result<u64, CountError> {
        let root = self.find(id)?;
        Ok(self.counts[&root])
    }

    fn union(&mut self, a: Id, b: Id) -> Result<Merge, CountError> {
        self.validate(a)?;
        self.validate(b)?;
        let left = self.uf.find(a).1;
        let right = self.uf.find(b).1;
        let count = if left == right {
            self.counts[&left]
        } else {
            self.counts[&left]
                .checked_add(self.counts[&right])
                .ok_or(CountError::Overflow)?
        };
        let merge = self
            .uf
            .union(a.via(()), b.via(()))
            .map_err(CountError::Contradiction)?;
        let root = match merge {
            Merge::Unchanged(root) | Merge::Linked(root) | Merge::Fresh(root) => root,
        };
        self.counts.remove(&left);
        self.counts.remove(&right);
        self.counts.insert(root, count);
        Ok(merge)
    }
}

fn main() {
    let mut uf = CountedUnionFind::new();
    let [a, b, c, d] = std::array::from_fn(|_| uf.makeset());
    for id in [a, b, c, d] {
        assert_eq!(uf.member_count(id), Ok(1));
    }
    println!("Initially: A=1, B=1, C=1, D=1");
    uf.union(a, b).unwrap();
    assert_eq!(uf.member_count(a), Ok(2));
    println!("Union A,B: class(A)=2");
    uf.union(c, d).unwrap();
    assert_eq!(uf.member_count(c), Ok(2));
    println!("Union C,D: class(C)=2");
    uf.union(b, c).unwrap();
    assert_eq!(uf.member_count(a), Ok(4));
    uf.union(a, d).unwrap();
    let root = uf.find(a).unwrap();
    for id in [a, b, c, d] {
        assert_eq!(uf.find(id), Ok(root));
        assert_eq!(uf.member_count(id), Ok(4));
    }
    println!("Union B,C then repeat A,D: count remains 4; all roots are {root:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_metadata(uf: &mut CountedUnionFind, ids: &[Id]) {
        let mut expected = HashMap::new();
        for &id in ids {
            *expected.entry(uf.find(id).unwrap()).or_insert(0u64) += 1;
        }
        assert_eq!(uf.counts, expected);
    }

    #[test]
    fn category_identity_and_composition() {
        assert_eq!(TrivialCategory.identity(&()), ());
        assert_eq!(TrivialCategory.compose(&(), &()), ());
    }

    #[test]
    fn trivial_limits() {
        assert!(matches!(
            TrivialCategory.pullback(&(), &(), &(), &()),
            Some(Pullback::LeftIsLimit(()))
        ));
        assert!(matches!(
            TrivialCategory.equalizer(&(), &(), &()),
            Some(Equalizer::Trivial)
        ));
    }

    #[test]
    fn singleton_member_count() {
        let mut uf = CountedUnionFind::new();
        assert!(uf.counts.is_empty());
        let a = uf.makeset();
        assert_eq!(uf.find(a), Ok(a));
        assert_eq!(uf.member_count(a), Ok(1));
        assert_metadata(&mut uf, &[a]);
    }

    #[test]
    fn distinct_classes_merge_once() {
        let mut uf = CountedUnionFind::new();
        let [a, b, c] = std::array::from_fn(|_| uf.makeset());
        assert_eq!(uf.union(a, b), Ok(Merge::Linked(a)));
        assert_eq!(uf.member_count(b), Ok(2));
        assert_eq!(uf.member_count(c), Ok(1));
        assert!(!uf.counts.contains_key(&b));
        assert_metadata(&mut uf, &[a, b, c]);
    }

    #[test]
    fn repeated_unions_do_not_double_count() {
        let mut uf = CountedUnionFind::new();
        let [a, b] = std::array::from_fn(|_| uf.makeset());
        uf.union(a, b).unwrap();
        for (x, y) in [(a, b), (b, a), (a, a), (b, b)] {
            assert_eq!(uf.union(x, y), Ok(Merge::Unchanged(a)));
            assert_eq!(uf.member_count(b), Ok(2));
        }
        assert_metadata(&mut uf, &[a, b]);
    }

    #[test]
    fn chained_merges_change_representatives() {
        let mut uf = CountedUnionFind::new();
        let [a, b, c, d] = std::array::from_fn(|_| uf.makeset());
        uf.union(a, b).unwrap();
        assert_eq!(uf.find(b), Ok(a));
        uf.union(c, b).unwrap(); // old representative a now hangs under c
        assert_eq!(uf.find(a), Ok(c));
        uf.union(d, a).unwrap(); // old representative c now hangs under d
        assert_eq!(uf.find(b), Ok(d));
        assert_eq!(uf.member_count(a), Ok(4));
        assert_metadata(&mut uf, &[a, b, c, d]);
    }

    #[test]
    fn find_and_path_splitting_preserve_metadata() {
        let mut uf = CountedUnionFind::new();
        let ids: Vec<_> = (0..8).map(|_| uf.makeset()).collect();
        for i in 1..ids.len() {
            uf.union(ids[i], ids[i - 1]).unwrap();
        }
        let before = uf.counts.clone();
        for _ in 0..3 {
            for &id in &ids {
                assert_eq!(uf.find(id), Ok(ids[7]));
                assert_eq!(uf.member_count(id), Ok(8));
            }
        }
        assert_eq!(uf.counts, before);
        assert_metadata(&mut uf, &ids);
    }

    #[test]
    fn invalid_union_preserves_metadata_and_partition() {
        let mut uf = CountedUnionFind::new();
        let [a, b] = std::array::from_fn(|_| uf.makeset());
        let invalid = Id(99);
        let before = uf.counts.clone();
        for (x, y) in [(a, invalid), (invalid, b)] {
            assert_eq!(uf.union(x, y), Err(CountError::InvalidId(invalid)));
            assert_eq!(uf.counts, before);
            assert_eq!(uf.find(a), Ok(a));
            assert_eq!(uf.find(b), Ok(b));
        }
        assert_eq!(
            uf.member_count(invalid),
            Err(CountError::InvalidId(invalid))
        );
    }

    #[test]
    fn four_element_demonstration() {
        let mut uf = CountedUnionFind::new();
        let ids @ [a, b, c, d] = std::array::from_fn(|_| uf.makeset());
        for id in ids {
            assert_eq!(uf.member_count(id), Ok(1));
        }
        uf.union(a, b).unwrap();
        assert_eq!(uf.member_count(a), Ok(2));
        uf.union(c, d).unwrap();
        assert_eq!(uf.member_count(c), Ok(2));
        uf.union(b, c).unwrap();
        assert_eq!(uf.member_count(a), Ok(4));
        assert_eq!(uf.union(a, d), Ok(Merge::Unchanged(a)));
        for id in ids {
            assert_eq!(uf.find(id), Ok(a));
        }
        assert_metadata(&mut uf, &ids);
    }

    #[test]
    fn representatives_do_not_add_members() {
        let mut uf = CountedUnionFind::new();
        let ids: Vec<_> = (0..6).map(|_| uf.makeset()).collect();
        for &id in &ids[1..] {
            assert!(matches!(uf.union(id, ids[0]), Ok(Merge::Linked(_))));
        }
        assert_eq!(uf.uf.len(), ids.len());
        assert_eq!(uf.counts.len(), 1);
        assert_eq!(uf.member_count(ids[0]), Ok(6));
        let new_user = uf.makeset();
        assert_eq!(uf.member_count(new_user), Ok(1));
    }

    #[test]
    fn overflow_rejection_is_atomic() {
        let mut uf = CountedUnionFind::new();
        let [a, b] = std::array::from_fn(|_| uf.makeset());
        uf.counts.insert(a, u64::MAX);
        let before = uf.counts.clone();
        assert_eq!(uf.union(a, b), Err(CountError::Overflow));
        assert_eq!(uf.counts, before);
        assert_eq!(uf.find(a), Ok(a));
        assert_eq!(uf.find(b), Ok(b));
        assert_eq!(uf.union(a, a), Ok(Merge::Unchanged(a)));
        assert_eq!(uf.member_count(a), Ok(u64::MAX));
    }

    #[test]
    fn short_sequences_match_reference_partitions() {
        for sequence in 0..4096usize {
            let mut uf = CountedUnionFind::new();
            let ids: [Id; 4] = std::array::from_fn(|_| uf.makeset());
            let mut classes = [0, 1, 2, 3];
            let mut choices = sequence;
            for _ in 0..3 {
                let pair = choices % 16;
                choices /= 16;
                let (a, b) = (pair / 4, pair % 4);
                uf.union(ids[a], ids[b]).unwrap();
                let (old, new) = (classes[b], classes[a]);
                for label in &mut classes {
                    if *label == old {
                        *label = new;
                    }
                }
                for i in 0..4 {
                    let expected =
                        classes.iter().filter(|&&label| label == classes[i]).count() as u64;
                    assert_eq!(uf.member_count(ids[i]), Ok(expected));
                    for j in 0..4 {
                        assert_eq!(uf.find(ids[i]) == uf.find(ids[j]), classes[i] == classes[j]);
                    }
                }
                assert_metadata(&mut uf, &ids);
            }
        }
    }

    #[test]
    fn foreign_ids_alias_local_numeric_ids() {
        let mut local = CountedUnionFind::new();
        let local_id = local.makeset();
        let mut foreign = CountedUnionFind::new();
        let foreign_id = foreign.makeset();
        assert_eq!(local_id, foreign_id);
        assert_eq!(local.member_count(foreign_id), Ok(1));
    }
}
