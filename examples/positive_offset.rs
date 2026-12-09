//! - Category: the one-object category of the additive monoid of natural numbers.
//! - Arrows: nonnegative offsets, composed by addition with identity 0.
//! - Pullback: legs max(f, g) - f or max(f, g) - g. Never a new node.
//! - Equalizer: identity for equal offsets, nonexistent otherwise.
//!
//! Source: [Zucker, Monus, Factor, and Thinning Union Finds](https://www.philipzucker.com/thin_monus_uf/).

use catuf::UnionFind;
use catuf::category::{Category, Equalizer, Limits, Pullback};
use catuf::types::{Contradiction, Merge};

struct PositiveOffset;

impl Category for PositiveOffset {
    type Object = ();
    type Arrow = u64;

    fn identity(&self, _: &()) -> u64 {
        0
    }

    /// Panics if the offset sum exceeds u64::MAX.
    fn compose(&self, f: &u64, g: &u64) -> u64 {
        f.checked_add(*g).expect("positive-offset label overflow")
    }
}

impl Limits for PositiveOffset {
    fn pullback(&self, _: &(), f: &u64, _: &(), g: &u64) -> Option<Pullback<u64, ()>> {
        Some(if f >= g {
            Pullback::LeftIsLimit(f - g)
        } else {
            Pullback::RightIsLimit(g - f)
        })
    }

    fn equalizer(&self, _: &(), f: &u64, g: &u64) -> Option<Equalizer<u64, ()>> {
        if f == g {
            Some(Equalizer::Trivial)
        } else {
            None
        }
    }
}

fn main() {
    let mut uf = UnionFind::new(PositiveOffset);
    let a = uf.makeset(());
    let b = uf.makeset(());
    assert_eq!(uf.union(a.via(1), b.via(2)), Ok(Merge::Linked(b)));
    assert_eq!(uf.find(a), (1, b));
    println!("1 + a = 2 + b implies a = 1 + b");

    let mut reversed = UnionFind::new(PositiveOffset);
    let a = reversed.makeset(());
    let b = reversed.makeset(());
    assert_eq!(reversed.union(b.via(2), a.via(1)), Ok(Merge::Linked(b)));
    assert_eq!(reversed.find(a), (1, b));
    assert_eq!(reversed.union(a.via(0), b.via(0)), Err(Contradiction));
    println!("Both linking directions preserve the relation; a = b is rejected");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pullback_boundary_differences() {
        let cat = PositiveOffset;
        assert!(matches!(
            cat.pullback(&(), &u64::MAX, &(), &0),
            Some(Pullback::LeftIsLimit(u64::MAX))
        ));
        assert!(matches!(
            cat.pullback(&(), &0, &(), &u64::MAX),
            Some(Pullback::RightIsLimit(u64::MAX))
        ));
        assert!(matches!(
            cat.pullback(&(), &u64::MAX, &(), &u64::MAX),
            Some(Pullback::LeftIsLimit(0))
        ));
    }

    #[test]
    fn both_linking_directions() {
        for reverse in [false, true] {
            let mut uf = UnionFind::new(PositiveOffset);
            let a = uf.makeset(());
            let b = uf.makeset(());
            let result = if reverse {
                uf.union(b.via(2), a.via(1))
            } else {
                uf.union(a.via(1), b.via(2))
            };
            assert_eq!(result, Ok(Merge::Linked(b)));
            assert_eq!(uf.find(a), (1, b));
            assert_eq!(uf.find(b), (0, b));
            assert_eq!(uf.len(), 2);
        }
    }

    #[test]
    fn equal_labels_link_without_offset() {
        let mut uf = UnionFind::new(PositiveOffset);
        let a = uf.makeset(());
        let b = uf.makeset(());
        assert_eq!(uf.union(a.via(0), b.via(0)), Ok(Merge::Linked(a)));
        assert_eq!(uf.find(b), (0, a));
    }

    #[test]
    fn chained_and_repeated_unions() {
        let mut uf = UnionFind::new(PositiveOffset);
        let a = uf.makeset(());
        let b = uf.makeset(());
        let c = uf.makeset(());
        uf.union(a.via(1), b.via(2)).unwrap(); // a = 1 + b
        uf.union(b.via(0), c.via(3)).unwrap(); // b = 3 + c
        for _ in 0..3 {
            assert_eq!(uf.find(a), (4, c));
            assert_eq!(uf.find(b), (3, c));
            assert_eq!(uf.union(a.via(1), b.via(2)), Ok(Merge::Unchanged(c)));
            assert_eq!(uf.union(b.via(2), a.via(1)), Ok(Merge::Unchanged(c)));
        }
        assert_eq!(uf.len(), 3);
    }

    #[test]
    fn contradictions_preserve_relationships() {
        let mut uf = UnionFind::new(PositiveOffset);
        let a = uf.makeset(());
        let b = uf.makeset(());
        uf.union(a.via(1), b.via(2)).unwrap();
        assert_eq!(uf.union(a.via(0), a.via(1)), Err(Contradiction));
        assert_eq!(uf.union(a.via(0), b.via(0)), Err(Contradiction));
        assert_eq!(uf.find(a), (1, b));
        assert_eq!(uf.find(b), (0, b));
        assert_eq!(uf.len(), 2);
    }

    #[test]
    #[should_panic(expected = "positive-offset label overflow")]
    fn composition_overflow_panics() {
        PositiveOffset.compose(&u64::MAX, &1);
    }

    #[test]
    #[should_panic(expected = "positive-offset label overflow")]
    fn term_accumulation_overflow_panics() {
        let mut uf = UnionFind::new(PositiveOffset);
        let a = uf.makeset(());
        let b = uf.makeset(());
        uf.union(a.via(0), b.via(u64::MAX)).unwrap();
        uf.union(a.via(1), b.via(0)).unwrap();
    }

    #[test]
    #[should_panic(expected = "positive-offset label overflow")]
    fn path_accumulation_overflow_panics() {
        let mut uf = UnionFind::new(PositiveOffset);
        let a = uf.makeset(());
        let b = uf.makeset(());
        let c = uf.makeset(());
        uf.union(a.via(0), b.via(u64::MAX)).unwrap();
        uf.union(b.via(0), c.via(1)).unwrap();
        uf.find(a);
    }

    #[test]
    fn small_label_unions_reconstruct_constraints() {
        for f in 0..8u64 {
            for g in 0..8u64 {
                let mut uf = UnionFind::new(PositiveOffset);
                let a = uf.makeset(());
                let b = uf.makeset(());
                let merge = uf.union(a.via(f), b.via(g)).unwrap();
                let (p, ra) = uf.find(a);
                let (q, rb) = uf.find(b);
                assert_eq!(ra, rb);
                assert_eq!(f + p, g + q);
                assert_eq!(p.min(q), 0);
                assert_eq!(merge, Merge::Linked(if f >= g { a } else { b }));
                assert_eq!(uf.union(b.via(g), a.via(f)), Ok(Merge::Unchanged(ra)));
                assert_eq!(uf.union(a.via(f + 1), b.via(g)), Err(Contradiction));
                assert_eq!(uf.find(a), (p, ra));
                assert_eq!(uf.find(b), (q, rb));
                assert_eq!(uf.len(), 2);
            }
        }
    }
}
