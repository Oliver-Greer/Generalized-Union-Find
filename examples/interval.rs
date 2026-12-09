//! - Category: nonempty closed i64 intervals ordered by inclusion.
//! - Arrows: unique inclusions I ⊆ J, represented by ().
//! - Pullback: nonempty intersection, nonexistent for disjoint intervals.
//! - Equalizer: always trivial because parallel inclusions are equal.
//!
//! Source: [Leinster, Basic Category Theory](https://arxiv.org/abs/1612.09375), poset categories and limits.

use catuf::UnionFind;
use catuf::category::{Category, Equalizer, Limits, Pullback};
use catuf::types::Contradiction;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Interval {
    lower: i64,
    upper: i64,
}

impl Interval {
    fn new(lower: i64, upper: i64) -> Self {
        assert!(lower <= upper, "interval must be nonempty");
        Self { lower, upper }
    }
}

struct Intervals;

impl Category for Intervals {
    type Object = Interval;
    type Arrow = ();

    fn identity(&self, _: &Interval) {}

    fn compose(&self, _: &(), _: &()) {}
}

impl Limits for Intervals {
    /// For inclusions into a common superinterval, intersection is their greatest lower bound.
    fn pullback(
        &self,
        left: &Interval,
        _: &(),
        right: &Interval,
        _: &(),
    ) -> Option<Pullback<(), Interval>> {
        let lower = left.lower.max(right.lower);
        let upper = left.upper.min(right.upper);
        if lower > upper {
            return None;
        }
        let intersection = Interval::new(lower, upper);
        Some(if intersection == *left {
            Pullback::LeftIsLimit(())
        } else if intersection == *right {
            Pullback::RightIsLimit(())
        } else {
            Pullback::NewLimit {
                obj: intersection,
                q1: (),
                q2: (),
            }
        })
    }

    fn equalizer(&self, _: &Interval, _: &(), _: &()) -> Option<Equalizer<(), Interval>> {
        Some(Equalizer::Trivial)
    }
}

fn main() {
    let mut uf = UnionFind::new(Intervals);
    let a = uf.makeset(Interval::new(0, 10));
    let b = uf.makeset(Interval::new(5, 15));
    uf.union(a.via(()), b.via(())).unwrap();
    assert_eq!(*uf.class_obj(a), Interval::new(5, 10));
    println!("Merged [0, 10] and [5, 15]: {:?}", uf.class_obj(a));

    let c = uf.makeset(Interval::new(7, 8));
    uf.union(a.via(()), c.via(())).unwrap();
    assert_eq!(*uf.class_obj(b), Interval::new(7, 8));
    println!("Refined with [7, 8]: {:?}", uf.class_obj(b));

    let d = uf.makeset(Interval::new(20, 30));
    assert_eq!(uf.union(b.via(()), d.via(())), Err(Contradiction));
    println!("Rejected disjoint [20, 30]");
}

#[cfg(test)]
mod tests {
    use super::*;
    use catuf::types::Merge;

    #[test]
    fn overlapping_bounds_create_a_shared_interval() {
        let mut uf = UnionFind::new(Intervals);
        let a = uf.makeset(Interval::new(0, 10));
        let b = uf.makeset(Interval::new(5, 15));
        let Ok(Merge::Fresh(root)) = uf.union(a.via(()), b.via(())) else {
            panic!("expected an intersection root");
        };
        assert_eq!(uf.find(a), ((), root));
        assert_eq!(uf.find(b), ((), root));
        assert_eq!(*uf.class_obj(a), Interval::new(5, 10));
        assert_eq!(uf.len(), 3);
    }

    #[test]
    fn contained_bounds_reuse_the_narrower_root() {
        for reverse in [false, true] {
            let mut uf = UnionFind::new(Intervals);
            let narrow = uf.makeset(Interval::new(2, 4));
            let wide = uf.makeset(Interval::new(0, 10));
            let merge = if reverse {
                uf.union(wide.via(()), narrow.via(()))
            } else {
                uf.union(narrow.via(()), wide.via(()))
            };
            assert_eq!(merge, Ok(Merge::Linked(narrow)));
            assert_eq!(uf.find(wide), ((), narrow));
            assert_eq!(*uf.class_obj(wide), Interval::new(2, 4));
            assert_eq!(uf.len(), 2);
        }
    }

    #[test]
    fn repeated_constraints_preserve_bounds_and_node_count() {
        let mut uf = UnionFind::new(Intervals);
        let a = uf.makeset(Interval::new(0, 10));
        let b = uf.makeset(Interval::new(5, 15));
        uf.union(a.via(()), b.via(())).unwrap();
        let (_, root) = uf.find(a);
        assert_eq!(uf.union(b.via(()), a.via(())), Ok(Merge::Unchanged(root)));
        assert_eq!(uf.union(a.via(()), a.via(())), Ok(Merge::Unchanged(root)));
        assert_eq!(*uf.class_obj(a), Interval::new(5, 10));
        assert_eq!(uf.len(), 3);
    }

    #[test]
    fn disjoint_constraints_preserve_existing_classes() {
        let mut uf = UnionFind::new(Intervals);
        let a = uf.makeset(Interval::new(0, 2));
        let b = uf.makeset(Interval::new(3, 5));
        assert_eq!(uf.union(a.via(()), b.via(())), Err(Contradiction));
        assert_eq!(uf.find(a), ((), a));
        assert_eq!(uf.find(b), ((), b));
        assert_eq!(*uf.class_obj(a), Interval::new(0, 2));
        assert_eq!(*uf.class_obj(b), Interval::new(3, 5));
        assert_eq!(uf.len(), 2);
    }

    #[test]
    fn touching_bounds_retain_the_endpoint() {
        let mut uf = UnionFind::new(Intervals);
        let a = uf.makeset(Interval::new(0, 5));
        let b = uf.makeset(Interval::new(5, 9));
        uf.union(a.via(()), b.via(())).unwrap();
        assert_eq!(*uf.class_obj(a), Interval::new(5, 5));
    }

    #[test]
    fn refinements_follow_a_changed_representative() {
        let mut uf = UnionFind::new(Intervals);
        let a = uf.makeset(Interval::new(0, 10));
        let b = uf.makeset(Interval::new(5, 15));
        uf.union(a.via(()), b.via(())).unwrap();
        let narrow = uf.makeset(Interval::new(6, 8));
        assert_eq!(
            uf.union(a.via(()), narrow.via(())),
            Ok(Merge::Linked(narrow))
        );
        for id in [a, b, narrow] {
            assert_eq!(uf.find(id), ((), narrow));
            assert_eq!(*uf.class_obj(id), Interval::new(6, 8));
        }
    }

    #[test]
    fn extreme_endpoints_need_no_arithmetic() {
        let mut uf = UnionFind::new(Intervals);
        let a = uf.makeset(Interval::new(i64::MIN, 0));
        let b = uf.makeset(Interval::new(0, i64::MAX));
        uf.union(a.via(()), b.via(())).unwrap();
        assert_eq!(*uf.class_obj(a), Interval::new(0, 0));
    }

    #[test]
    #[should_panic(expected = "interval must be nonempty")]
    fn reversed_bounds_are_rejected() {
        Interval::new(4, 3);
    }
}
