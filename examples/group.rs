//! Labeled union-find over the finite cyclic group Z/12Z.
//!
//! Run: `cargo run --offline --example group`.
//! Test: `cargo test --offline --example group`.
//!
//! The category has one object, represented by `()`. Its morphisms are the
//! residues 0..12. Identity is 0; composition `f ∘ g` is addition modulo 12,
//! and every arrow has inverse `-f` modulo 12. The private residue field and
//! constructor keep all arrows canonical; intermediates use u16 to avoid u8
//! overflow. This fixed finite group requires no arithmetic dependencies.
//!
//! For a pullback of f and g, choose legs p = 0 and q = -g + f, so
//! f ∘ p = g ∘ q. This is universal: any cone (a, b) satisfying
//! f ∘ a = g ∘ b factors uniquely through these legs via u = a, since
//! p ∘ u = a and q ∘ u = b by group cancellation. The library's
//! `LeftIsLimit(q)` retains the left root and attaches the right root with q.
//!
//! Equal arrows have the identity as equalizer. Distinct arrows have no
//! equalizing arrow: f ∘ e = g ∘ e implies f = g by cancellation. Thus
//! equal labels return `Trivial`, and unequal labels return `None` (which
//! union reports as `Contradiction`). This category has all pullbacks but
//! only these partial equalizers, as permitted by the `Option` API.
//!
//! In catuf, `a.via(f)` denotes f ∘ a, and `find(a)` returns (l, r) with
//! a = l ∘ r. Path splitting composes child labels before parent labels.
//! This example follows that orientation; addition is commutative, so its
//! tests alone cannot distinguish reversed composition in the generic library.
//! Nodes denote unknown arrows, not extra objects of the category.
//!
//! Cost: category operations take O(1) time and space for this fixed group.
//! This says nothing about the number of forest edges traversed by find;
//! catuf uses path splitting without a union-by-rank policy.
//! IDs passed directly to catuf must come from the same UnionFind instance;
//! fabricated or foreign IDs are unsupported (numeric IDs carry no provenance).
//!
//! Source status: exact source verification is incomplete offline. Zucker is
//! the labeled-union-find precedent; the cyclic specialization and cancellation/
//! universal-property arguments above are this example's explicit derivation.
//!
//! Sources:
//! - Tom Leinster, *Basic Category Theory* (2014), categories and limits:
//!   <https://arxiv.org/abs/1612.09375>.
//! - Philip Zucker, *Monus, Factor, and Thinning Union Finds* (2026),
//!   offset/group labeled union-find and the pullback interpretation:
//!   <https://www.philipzucker.com/thin_monus_uf/>.

use catuf::UnionFind;
use catuf::category::{Category, Equalizer, Limits, Pullback};
use catuf::types::{Contradiction, Merge};

const MODULUS: u16 = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Residue(u8);

impl Residue {
    fn new(value: u16) -> Self {
        Self((value % MODULUS) as u8)
    }

    fn inverse(self) -> Self {
        Self::new(MODULUS - u16::from(self.0))
    }
}

struct CyclicGroup;

impl Category for CyclicGroup {
    type Object = ();
    type Arrow = Residue;

    fn identity(&self, _: &()) -> Residue {
        Residue::new(0)
    }

    fn compose(&self, f: &Residue, g: &Residue) -> Residue {
        Residue::new(u16::from(f.0) + u16::from(g.0))
    }
}

impl Limits for CyclicGroup {
    fn pullback(&self, _: &(), f: &Residue, _: &(), g: &Residue) -> Option<Pullback<Residue, ()>> {
        Some(Pullback::LeftIsLimit(self.compose(&g.inverse(), f)))
    }

    fn equalizer(&self, _: &(), f: &Residue, g: &Residue) -> Option<Equalizer<Residue, ()>> {
        if f == g {
            Some(Equalizer::Trivial)
        } else {
            None
        }
    }
}

fn main() {
    let mut uf = UnionFind::new(CyclicGroup);
    let a = uf.makeset(());
    let b = uf.makeset(());

    // Assert 9 + a = 3 + b; therefore b = 6 + a in Z/12Z.
    assert_eq!(
        uf.union(a.via(Residue::new(9)), b.via(Residue::new(3))),
        Ok(Merge::Linked(a))
    );
    let (label, root) = uf.find(b);
    assert_eq!((label, root), (Residue::new(6), a));
    println!("Z/12Z: b = {} + a (root {root:?})", label.0);

    // A second, incompatible relationship must be rejected.
    assert_eq!(
        uf.union(b.via(Residue::new(0)), a.via(Residue::new(5))),
        Err(Contradiction)
    );
    println!("Rejected contradictory constraint b = 5 + a");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity() {
        let cat = CyclicGroup;
        let id = cat.identity(&());
        for value in 0..MODULUS {
            let f = Residue::new(value);
            assert_eq!(cat.compose(&id, &f), f);
            assert_eq!(cat.compose(&f, &id), f);
        }
    }

    #[test]
    fn composition() {
        let cat = CyclicGroup;
        assert_eq!(
            cat.compose(&Residue::new(9), &Residue::new(8)),
            Residue::new(5)
        );
        assert_eq!(Residue::new(u16::MAX), Residue::new(u16::MAX % MODULUS));
        for a in 0..MODULUS {
            for b in 0..MODULUS {
                for c in 0..MODULUS {
                    let (f, g, h) = (Residue::new(a), Residue::new(b), Residue::new(c));
                    assert_eq!(
                        cat.compose(&f, &cat.compose(&g, &h)),
                        cat.compose(&cat.compose(&f, &g), &h)
                    );
                }
            }
        }
    }

    #[test]
    fn inverses() {
        let cat = CyclicGroup;
        for value in 0..MODULUS {
            let f = Residue::new(value);
            assert_eq!(cat.compose(&f, &f.inverse()), cat.identity(&()));
            assert_eq!(cat.compose(&f.inverse(), &f), cat.identity(&()));
        }
    }

    #[test]
    fn pullbacks_are_universal() {
        let cat = CyclicGroup;
        for f in 0..MODULUS {
            for g in 0..MODULUS {
                let (f, g) = (Residue::new(f), Residue::new(g));
                let Some(Pullback::LeftIsLimit(q)) = cat.pullback(&(), &f, &(), &g) else {
                    panic!("expected left root to be the pullback");
                };
                let p = cat.identity(&());
                assert_eq!(cat.compose(&f, &p), cat.compose(&g, &q));
                for a in 0..MODULUS {
                    for b in 0..MODULUS {
                        let (a, b) = (Residue::new(a), Residue::new(b));
                        if cat.compose(&f, &a) == cat.compose(&g, &b) {
                            let factors = (0..MODULUS)
                                .filter(|&u| {
                                    let u = Residue::new(u);
                                    cat.compose(&p, &u) == a && cat.compose(&q, &u) == b
                                })
                                .count();
                            assert_eq!(factors, 1);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn equalizers() {
        let cat = CyclicGroup;
        for f in 0..MODULUS {
            for g in 0..MODULUS {
                let (f, g) = (Residue::new(f), Residue::new(g));
                if f == g {
                    assert!(matches!(
                        cat.equalizer(&(), &f, &g),
                        Some(Equalizer::Trivial)
                    ));
                } else {
                    assert!(cat.equalizer(&(), &f, &g).is_none());
                    for e in 0..MODULUS {
                        let e = Residue::new(e);
                        assert_ne!(cat.compose(&f, &e), cat.compose(&g, &e));
                    }
                }
            }
        }
    }

    #[test]
    fn labeled_union() {
        let mut uf = UnionFind::new(CyclicGroup);
        let a = uf.makeset(());
        let b = uf.makeset(());
        assert_eq!(uf.find(a), (Residue::new(0), a));
        assert_eq!(
            uf.union(a.via(Residue::new(9)), b.via(Residue::new(3))),
            Ok(Merge::Linked(a))
        );
        assert_eq!(uf.find(b), (Residue::new(6), a));
        assert_eq!(uf.len(), 2);
    }

    #[test]
    fn repeated_union() {
        let mut uf = UnionFind::new(CyclicGroup);
        let a = uf.makeset(());
        let b = uf.makeset(());
        uf.union(a.via(Residue::new(9)), b.via(Residue::new(3)))
            .unwrap();
        for _ in 0..3 {
            assert_eq!(
                uf.union(a.via(Residue::new(9)), b.via(Residue::new(3))),
                Ok(Merge::Unchanged(a))
            );
            assert_eq!(
                uf.union(b.via(Residue::new(3)), a.via(Residue::new(9))),
                Ok(Merge::Unchanged(a))
            );
        }
        assert_eq!(uf.len(), 2);
    }

    #[test]
    fn contradictions_preserve_relationships() {
        let mut uf = UnionFind::new(CyclicGroup);
        let a = uf.makeset(());
        let b = uf.makeset(());
        uf.union(a.via(Residue::new(9)), b.via(Residue::new(3)))
            .unwrap();
        assert_eq!(
            uf.union(a.via(Residue::new(0)), a.via(Residue::new(1))),
            Err(Contradiction)
        );
        assert_eq!(
            uf.union(b.via(Residue::new(0)), a.via(Residue::new(5))),
            Err(Contradiction)
        );
        assert_eq!(uf.find(b), (Residue::new(6), a));
        assert_eq!(uf.len(), 2);
    }

    #[test]
    fn path_splitting_preserves_composed_labels() {
        let mut uf = UnionFind::new(CyclicGroup);
        let a = uf.makeset(());
        let b = uf.makeset(());
        let c = uf.makeset(());
        // b = 8 + a, then a = 7 + c, so b = 3 + c modulo 12.
        uf.union(a.via(Residue::new(8)), b.via(Residue::new(0)))
            .unwrap();
        uf.union(c.via(Residue::new(7)), a.via(Residue::new(0)))
            .unwrap();
        for _ in 0..3 {
            assert_eq!(uf.find(b), (Residue::new(3), c));
            assert_eq!(uf.find(a), (Residue::new(7), c));
        }
    }

    #[test]
    fn numeric_inputs_normalize_and_union_by_residue() {
        // Independent oracle: residue is the remainder after repeated subtraction.
        for value in 0..=u16::MAX {
            let mut remainder = value;
            while remainder >= 12 {
                remainder -= 12;
            }
            assert_eq!(Residue::new(value).0, remainder as u8);
        }
        let mut uf = UnionFind::new(CyclicGroup);
        let a = uf.makeset(());
        let b = uf.makeset(());
        assert_eq!(
            uf.union(a.via(Residue::new(13)), b.via(Residue::new(1))),
            Ok(Merge::Linked(a))
        );
        assert_eq!(uf.find(b), (Residue::new(0), a));
        assert_eq!(
            uf.union(a.via(Residue::new(25)), b.via(Residue::new(1))),
            Ok(Merge::Unchanged(a))
        );
    }
}
