//! Thinning union-find over finite ordered contexts and increasing injections.
//!
//! Run: `cargo run --offline --example thinning`.
//! Test: `cargo test --offline --example thinning`.
//!
//! Objects are sizes n representing contexts [0,n). An arrow n -> m is a
//! strictly increasing list of n distinct indices below m: the images of the
//! source variables in the destination context. This models order-preserving
//! variable renaming/weakening, not permutations, substitution, or typed
//! contexts. Empty contexts and their unique injections are included.
//!
//! `Thin` stores the codomain size and sorted image indices; domain size is
//! the list length. Its constructor rejects duplicates, disorder and out-of-range
//! positions. Identity on n is [0,...,n-1]. For f:b->c and g:a->b,
//! compose(f,g):a->c has images f[g[i]]. This is f ∘ g, NOT g ∘ f.
//! Construction and composition are linear in their output size.
//!
//! For f:a->c and g:b->c, merge their sorted images in O(a+b) time.
//! Their intersection has size k. Each common position gives a preimage index
//! in a and b, producing pullback legs p:k->a and q:k->b with f ∘ p=g ∘ q.
//! Any cone x:s->a,y:s->b with f ∘ x=g ∘ y selects only common positions.
//! Their ranks in the sorted intersection determine a unique increasing map
//! u:s->k with p ∘ u=x and q ∘ u=y: this is the universal property.
//! If a leg is identity we reuse that root; otherwise union creates a k-root.
//! For images [0,2] and [1,2] in context 3, k=1 and both legs are [1]:
//! only common position 2 remains. A disjoint intersection gives k=0.
//!
//! Equalizers are different from image intersections. For parallel arrows
//! f,g:a->b retain the domain indices i where f[i]=g[i]. The injection
//! e:k->a of those indices satisfies f ∘ e=g ∘ e. Any equalizing injection
//! selects those indices and factors uniquely through e. Equal arrows return
//! `Trivial`; a proper restriction returns `NewLimit`, including k=0.
//!
//! Actual catuf orientation: a node is an unknown arrow S->n, a parent edge
//! child=label ∘ parent has label root_context->child_context, and find returns
//! precisely that composite label. `a.via(f)` is f ∘ a. Thus makeset(a) and
//! makeset(b) accept labels a->c and b->c into the SAME codomain. `NewLimit`
//! passes p as q1 and q as q2; equalizer e attaches the old root under k.
//! The root object changes to the smaller context, without changing the
//! codomain of existing node arrows. Tests exercise noncommuting composition.
//!
//! Limits exist for every well-typed cospan/parallel pair here, so valid
//! constraints never yield `Contradiction`: even a zero-sized context is a
//! legitimate solution. This describes unknown arrows whose shared source S
//! is not fixed by catuf. A separately required nonempty S could make an empty
//! limit impossible, but enforcing such a requirement is outside this example.
//!
//! The generic API does not encode arrow endpoints or original node sizes in
//! Rust types. This implementation checks dimensions at composition and limit
//! calls and panics on malformed inputs; those are API errors, not mathematical
//! contradictions. Raw Id::via cannot validate a term in isolation. An invalid
//! call may already have compressed paths; no rollback is promised. Sizes are
//! usize and storage is bounded by memory. No numeric offset arithmetic or
//! external dependencies are required; composition allocates one output vector
//! and pullback allocates its two legs, with no auxiliary intersection vector.
//!
//! Equalizer computation takes O(a) time and O(k) output storage; trivial
//! equalizers need no new arrow. Identity takes O(n) output time/space. Stored
//! labels may also be cloned by find, and forest traversal costs are separate.
//! IDs must originate from the same UnionFind instance; dimensions cannot
//! establish the provenance of a raw numeric ID.
//!
//! Source status: exact source verification is incomplete offline. Zucker is
//! the thinning-union-find precedent. The endpoint convention, pointwise
//! equalizer proof and universal-property arguments here are stated explicitly
//! as this example's construction, rather than attributed verbatim to the post.
//!
//! Source: Philip Zucker, *Monus, Factor, and Thinning Union Finds* (2026),
//! "Thinning Union Find": <https://www.philipzucker.com/thin_monus_uf/>.
//! Here arrows use the conventional small-to-large injection direction;
//! endpoint checks and composition above define the convention explicitly.

use catuf::UnionFind;
use catuf::category::{Category, Equalizer, Limits, Pullback};
use catuf::types::Merge;
use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Thin {
    codomain: usize,
    images: Vec<usize>,
}

impl Thin {
    fn new(codomain: usize, images: Vec<usize>) -> Self {
        assert!(
            images.iter().all(|&i| i < codomain),
            "thinning index out of range"
        );
        assert!(
            images.windows(2).all(|w| w[0] < w[1]),
            "thinning indices must strictly increase"
        );
        Self { codomain, images }
    }

    fn domain(&self) -> usize {
        self.images.len()
    }

    fn is_identity(&self) -> bool {
        // A sorted injection n->n can only be identity.
        self.domain() == self.codomain
    }
}

struct Thinnings;

impl Category for Thinnings {
    type Object = usize;
    type Arrow = Thin;

    fn identity(&self, &n: &usize) -> Thin {
        Thin::new(n, (0..n).collect())
    }

    fn compose(&self, f: &Thin, g: &Thin) -> Thin {
        assert_eq!(g.codomain, f.domain(), "composition dimension mismatch");
        Thin::new(f.codomain, g.images.iter().map(|&i| f.images[i]).collect())
    }
}

impl Limits for Thinnings {
    fn pullback(
        &self,
        &a: &usize,
        f: &Thin,
        &b: &usize,
        g: &Thin,
    ) -> Option<Pullback<Thin, usize>> {
        assert_eq!(a, f.domain(), "left domain mismatch");
        assert_eq!(b, g.domain(), "right domain mismatch");
        assert_eq!(f.codomain, g.codomain, "pullback codomain mismatch");
        let (mut i, mut j) = (0, 0);
        let (mut left, mut right) = (Vec::new(), Vec::new());
        while i < a && j < b {
            match f.images[i].cmp(&g.images[j]) {
                Ordering::Less => i += 1,
                Ordering::Greater => j += 1,
                Ordering::Equal => {
                    left.push(i);
                    right.push(j);
                    i += 1;
                    j += 1;
                }
            }
        }
        let k = left.len();
        let (p, q) = (Thin::new(a, left), Thin::new(b, right));
        Some(if p.is_identity() {
            Pullback::LeftIsLimit(q)
        } else if q.is_identity() {
            Pullback::RightIsLimit(p)
        } else {
            Pullback::NewLimit {
                obj: k,
                q1: p,
                q2: q,
            }
        })
    }

    fn equalizer(&self, &a: &usize, f: &Thin, g: &Thin) -> Option<Equalizer<Thin, usize>> {
        assert_eq!(a, f.domain(), "left domain mismatch");
        assert_eq!(a, g.domain(), "right domain mismatch");
        assert_eq!(f.codomain, g.codomain, "equalizer codomain mismatch");
        Some(if f == g {
            Equalizer::Trivial
        } else {
            let images = f
                .images
                .iter()
                .zip(&g.images)
                .enumerate()
                .filter_map(|(i, (x, y))| (x == y).then_some(i))
                .collect();
            let e = Thin::new(a, images);
            Equalizer::NewLimit { obj: e.domain(), e }
        })
    }
}

fn main() {
    let (f, g) = (Thin::new(3, vec![0, 2]), Thin::new(3, vec![1, 2]));
    let mut uf = UnionFind::new(Thinnings);
    let a = uf.makeset(2);
    let b = uf.makeset(2);
    let Ok(Merge::Fresh(c)) = uf.union(a.via(f.clone()), b.via(g.clone())) else {
        panic!("expected one-position fresh root");
    };
    let (p, root_a) = uf.find(a);
    let (q, root_b) = uf.find(b);
    assert_eq!((root_a, root_b), (c, c));
    assert_eq!(p, Thin::new(2, vec![1]));
    assert_eq!(q, Thin::new(2, vec![1]));
    assert_eq!(*uf.class_obj(c), 1);
    let common = Thinnings.compose(&f, &p);
    assert_eq!(common, Thinnings.compose(&g, &q));
    println!("[0, 2] and [1, 2] into context 3 share {:?}", common.images);
    println!("Fresh root {c:?} has context size 1; both parent legs select [1]");
    assert_eq!(uf.union(a.via(f), b.via(g)), Ok(Merge::Unchanged(c)));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Enumerate every injection with a given codomain (small contexts only).
    fn arrows(n: usize) -> Vec<Thin> {
        (0..(1usize << n))
            .map(|mask| Thin::new(n, (0..n).filter(|&i| mask & (1 << i) != 0).collect()))
            .collect()
    }

    fn pullback(f: &Thin, g: &Thin) -> (usize, Thin, Thin) {
        match Thinnings.pullback(&f.domain(), f, &g.domain(), g).unwrap() {
            Pullback::LeftIsLimit(q) => (f.domain(), Thinnings.identity(&f.domain()), q),
            Pullback::RightIsLimit(p) => (g.domain(), p, Thinnings.identity(&g.domain())),
            Pullback::NewLimit { obj, q1, q2 } => (obj, q1, q2),
        }
    }

    #[test]
    fn valid_empty_and_full_contexts() {
        assert_eq!(Thin::new(0, vec![]), Thinnings.identity(&0));
        assert_eq!(Thin::new(4, vec![0, 1, 2, 3]), Thinnings.identity(&4));
        assert_eq!(Thin::new(4, vec![]).domain(), 0);
    }

    #[test]
    fn invalid_thinnings() {
        for (n, images) in [(2, vec![0, 0]), (3, vec![2, 1]), (2, vec![2]), (0, vec![0])] {
            assert!(std::panic::catch_unwind(|| Thin::new(n, images)).is_err());
        }
    }

    #[test]
    fn identity_composition_and_associativity() {
        for f in arrows(4) {
            assert_eq!(Thinnings.compose(&Thinnings.identity(&4), &f), f);
            assert_eq!(Thinnings.compose(&f, &Thinnings.identity(&f.domain())), f);
            for g in arrows(f.domain()) {
                for h in arrows(g.domain()) {
                    assert_eq!(
                        Thinnings.compose(&f, &Thinnings.compose(&g, &h)),
                        Thinnings.compose(&Thinnings.compose(&f, &g), &h)
                    );
                }
            }
        }
        let f = Thin::new(3, vec![0, 2]);
        let g = Thin::new(2, vec![1]);
        assert_eq!(Thinnings.compose(&f, &g), Thin::new(3, vec![2]));
        // Arrows 1->2 and 2->3 do not compose in reverse:
        // endpoint checking exposes the composition orientation.
        assert!(std::panic::catch_unwind(|| Thinnings.compose(&g, &f)).is_err());
    }

    #[test]
    fn invalid_dimensions() {
        let f = Thin::new(3, vec![0, 2]);
        let g = Thin::new(4, vec![0, 2]);
        assert!(std::panic::catch_unwind(|| Thinnings.pullback(&1, &f, &2, &f)).is_err());
        assert!(std::panic::catch_unwind(|| Thinnings.pullback(&2, &f, &1, &f)).is_err());
        assert!(std::panic::catch_unwind(|| Thinnings.pullback(&2, &f, &2, &g)).is_err());
        assert!(std::panic::catch_unwind(|| Thinnings.equalizer(&1, &f, &f)).is_err());
        assert!(std::panic::catch_unwind(|| Thinnings.equalizer(&2, &f, &g)).is_err());
        let mut uf = UnionFind::new(Thinnings);
        let a = uf.makeset(1);
        let b = uf.makeset(2);
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                || uf.union(a.via(f.clone()), b.via(f.clone()))
            ))
            .is_err()
        );
    }

    #[test]
    fn pullback_commutativity_and_universality() {
        for n in 0..=4 {
            for f in arrows(n) {
                for g in arrows(n) {
                    let (k, p, q) = pullback(&f, &g);
                    assert_eq!(Thinnings.compose(&f, &p), Thinnings.compose(&g, &q));
                    for x in arrows(f.domain()) {
                        for y in arrows(g.domain()) {
                            if x.domain() == y.domain()
                                && Thinnings.compose(&f, &x) == Thinnings.compose(&g, &y)
                            {
                                let factors = arrows(k)
                                    .into_iter()
                                    .filter(|u| {
                                        u.domain() == x.domain()
                                            && Thinnings.compose(&p, u) == x
                                            && Thinnings.compose(&q, u) == y
                                    })
                                    .count();
                                assert_eq!(factors, 1);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn equalizers_and_universality() {
        for n in 0..=4 {
            for f in arrows(n) {
                for g in arrows(n).into_iter().filter(|g| g.domain() == f.domain()) {
                    let (k, e) = match Thinnings.equalizer(&f.domain(), &f, &g).unwrap() {
                        Equalizer::Trivial => (f.domain(), Thinnings.identity(&f.domain())),
                        Equalizer::NewLimit { obj, e } => (obj, e),
                    };
                    assert_eq!(Thinnings.compose(&f, &e), Thinnings.compose(&g, &e));
                    for x in arrows(f.domain()) {
                        if Thinnings.compose(&f, &x) == Thinnings.compose(&g, &x) {
                            assert_eq!(
                                arrows(k)
                                    .into_iter()
                                    .filter(|u| u.domain() == x.domain()
                                        && Thinnings.compose(&e, u) == x)
                                    .count(),
                                1
                            );
                        }
                    }
                }
            }
        }
        // Intersection is {1}, but it occurs at different domain indices:
        // the equalizer is empty, NOT a singleton intersection.
        let f = Thin::new(3, vec![0, 1]);
        let g = Thin::new(3, vec![1, 2]);
        assert!(matches!(
            Thinnings.equalizer(&2, &f, &g),
            Some(Equalizer::NewLimit { obj: 0, .. })
        ));
    }

    #[test]
    fn fresh_root_and_repeated_union() {
        let mut uf = UnionFind::new(Thinnings);
        let a = uf.makeset(2);
        let b = uf.makeset(2);
        let f = Thin::new(3, vec![0, 2]);
        let g = Thin::new(3, vec![1, 2]);
        let Ok(Merge::Fresh(c)) = uf.union(a.via(f.clone()), b.via(g.clone())) else {
            panic!("fresh root expected");
        };
        assert_ne!(c, a);
        assert_ne!(c, b);
        assert_eq!(*uf.class_obj(a), 1);
        assert_eq!(uf.find(a), (Thin::new(2, vec![1]), c));
        assert_eq!(uf.find(b), (Thin::new(2, vec![1]), c));
        for _ in 0..3 {
            assert_eq!(
                uf.union(a.via(f.clone()), b.via(g.clone())),
                Ok(Merge::Unchanged(c))
            );
            assert_eq!(
                uf.union(b.via(g.clone()), a.via(f.clone())),
                Ok(Merge::Unchanged(c))
            );
        }
        assert_eq!(uf.len(), 3);
    }

    #[test]
    fn different_sizes_and_existing_root_reuse() {
        for reverse in [false, true] {
            let mut uf = UnionFind::new(Thinnings);
            let a = uf.makeset(1);
            let b = uf.makeset(3);
            let f = Thin::new(4, vec![2]);
            let g = Thin::new(4, vec![0, 2, 3]);
            let result = if reverse {
                uf.union(b.via(g), a.via(f))
            } else {
                uf.union(a.via(f), b.via(g))
            };
            assert_eq!(result, Ok(Merge::Linked(a)));
            assert_eq!(uf.find(b), (Thin::new(3, vec![1]), a));
            assert_eq!(uf.len(), 2);
        }
    }

    #[test]
    fn path_splitting_preserves_orientation() {
        let mut uf = UnionFind::new(Thinnings);
        let a = uf.makeset(3);
        let b = uf.makeset(2);
        let c = uf.makeset(1);
        uf.union(
            a.via(Thinnings.identity(&3)),
            b.via(Thin::new(3, vec![0, 2])),
        )
        .unwrap();
        uf.union(b.via(Thinnings.identity(&2)), c.via(Thin::new(2, vec![1])))
            .unwrap();
        for _ in 0..3 {
            assert_eq!(uf.find(a), (Thin::new(3, vec![2]), c));
            assert_eq!(uf.find(b), (Thin::new(2, vec![1]), c));
            assert_eq!(*uf.class_obj(a), 1);
        }
    }

    #[test]
    fn same_root_equalizer_restricts_context() {
        let mut uf = UnionFind::new(Thinnings);
        let a = uf.makeset(2);
        let f = Thin::new(3, vec![0, 2]);
        let g = Thin::new(3, vec![1, 2]);
        let Ok(Merge::Fresh(c)) = uf.union(a.via(f.clone()), a.via(g.clone())) else {
            panic!("equalizer root expected");
        };
        assert_eq!(uf.find(a), (Thin::new(2, vec![1]), c));
        assert_eq!(*uf.class_obj(a), 1);
        assert_eq!(uf.union(a.via(f), a.via(g)), Ok(Merge::Unchanged(c)));
    }

    #[test]
    fn disjoint_images_give_empty_solution_not_contradiction() {
        let mut uf = UnionFind::new(Thinnings);
        let a = uf.makeset(1);
        let b = uf.makeset(1);
        let Ok(Merge::Fresh(c)) =
            uf.union(a.via(Thin::new(2, vec![0])), b.via(Thin::new(2, vec![1])))
        else {
            panic!("empty root expected");
        };
        assert_eq!(*uf.class_obj(c), 0);
        assert_eq!(uf.find(a), (Thin::new(1, vec![]), c));
        assert_eq!(uf.find(b), (Thin::new(1, vec![]), c));
    }

    #[test]
    fn empty_and_identity_unions() {
        let mut uf = UnionFind::new(Thinnings);
        let a = uf.makeset(0);
        let b = uf.makeset(2);
        assert_eq!(
            uf.union(a.via(Thin::new(2, vec![])), b.via(Thinnings.identity(&2))),
            Ok(Merge::Linked(a))
        );
        assert_eq!(uf.find(b), (Thin::new(2, vec![]), a));
        let c = uf.makeset(0);
        assert_eq!(
            uf.union(a.via(Thinnings.identity(&0)), c.via(Thinnings.identity(&0))),
            Ok(Merge::Linked(a))
        );
    }
}
