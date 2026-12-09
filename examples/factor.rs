//! - Category: the one-object category of positive integers under multiplication.
//! - Arrows: positive factors, composed by multiplication with identity 1.
//! - Pullback: legs g / gcd(f, g) and f / gcd(f, g).
//! - Equalizer: identity for equal factors, nonexistent otherwise.
//!
//! Source: [Zucker, Monus, Factor, and Thinning Union Finds](https://www.philipzucker.com/thin_monus_uf/).

use std::num::NonZeroU64;

use catuf::UnionFind;
use catuf::category::{Category, Equalizer, Limits, Pullback};
use catuf::types::{Contradiction, Merge};

type Factor = NonZeroU64;

/// Rejects zero labels.
fn factor(value: u64) -> Factor {
    Factor::new(value).expect("factor labels must be positive")
}

fn gcd(f: Factor, g: Factor) -> Factor {
    let (mut a, mut b) = (f.get(), g.get());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    factor(a)
}

#[cfg(test)]
fn lcm(f: Factor, g: Factor) -> Factor {
    factor(
        (f.get() / gcd(f, g))
            .checked_mul(g.get())
            .expect("factor LCM overflow"),
    )
}

struct FactorCategory;

impl Category for FactorCategory {
    type Object = ();
    type Arrow = Factor;

    fn identity(&self, _: &()) -> Factor {
        factor(1)
    }

    /// Panics if the factor product exceeds u64::MAX.
    fn compose(&self, f: &Factor, g: &Factor) -> Factor {
        factor(
            f.get()
                .checked_mul(g.get())
                .expect("factor composition overflow"),
        )
    }
}

impl Limits for FactorCategory {
    fn pullback(&self, _: &(), f: &Factor, _: &(), g: &Factor) -> Option<Pullback<Factor, ()>> {
        let divisor = gcd(*f, *g);
        let (p, q) = (factor(g.get() / divisor), factor(f.get() / divisor));
        Some(if p.get() == 1 {
            Pullback::LeftIsLimit(q)
        } else if q.get() == 1 {
            Pullback::RightIsLimit(p)
        } else {
            Pullback::NewLimit {
                obj: (),
                q1: p,
                q2: q,
            }
        })
    }

    fn equalizer(&self, _: &(), f: &Factor, g: &Factor) -> Option<Equalizer<Factor, ()>> {
        if f == g {
            Some(Equalizer::Trivial)
        } else {
            None
        }
    }
}

fn main() {
    let mut uf = UnionFind::new(FactorCategory);
    let a = uf.makeset(());
    let b = uf.makeset(());
    let Ok(Merge::Fresh(c)) = uf.union(a.via(factor(6)), b.via(factor(4))) else {
        panic!("expected a fresh representative");
    };
    assert_eq!(uf.find(a), (factor(2), c));
    assert_eq!(uf.find(b), (factor(3), c));
    assert_eq!(uf.len(), 3);
    println!("6*a = 4*b creates {c:?}: a = 2*c, b = 3*c");
    assert_eq!(
        uf.union(a.via(factor(6)), b.via(factor(4))),
        Ok(Merge::Unchanged(c))
    );
    assert_eq!(
        uf.union(a.via(factor(1)), b.via(factor(1))),
        Err(Contradiction)
    );
    println!("Repeated union is unchanged; contradictory a = b is rejected");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legs(f: u64, g: u64) -> (Factor, Factor) {
        match FactorCategory.pullback(&(), &factor(f), &(), &factor(g)) {
            Some(Pullback::LeftIsLimit(q)) => (factor(1), q),
            Some(Pullback::RightIsLimit(p)) => (p, factor(1)),
            Some(Pullback::NewLimit { q1, q2, .. }) => (q1, q2),
            None => panic!("positive factors always have a pullback"),
        }
    }

    #[test]
    fn identity_and_composition() {
        let cat = FactorCategory;
        assert_eq!(cat.identity(&()), factor(1));
        for n in [1, 2, 6, u64::MAX] {
            assert_eq!(cat.compose(&factor(1), &factor(n)), factor(n));
            assert_eq!(cat.compose(&factor(n), &factor(1)), factor(n));
        }
        assert_eq!(cat.compose(&factor(6), &factor(4)), factor(24));
        for a in 1..8 {
            for b in 1..8 {
                for c in 1..8 {
                    let (a, b, c) = (factor(a), factor(b), factor(c));
                    assert_eq!(
                        cat.compose(&a, &cat.compose(&b, &c)),
                        cat.compose(&cat.compose(&a, &b), &c)
                    );
                }
            }
        }
    }

    #[test]
    fn gcd_and_lcm_properties() {
        for a in 1..=16 {
            for b in 1..=16 {
                let d = gcd(factor(a), factor(b)).get();
                let l = lcm(factor(a), factor(b)).get();
                assert_eq!(gcd(factor(b), factor(a)).get(), d);
                assert_eq!(lcm(factor(b), factor(a)).get(), l);
                assert_eq!((a % d, b % d), (0, 0));
                assert_eq!((l % a, l % b), (0, 0));
                assert_eq!(d * l, a * b);
                assert!(
                    (1..=a.min(b))
                        .filter(|n| a % n == 0 && b % n == 0)
                        .all(|n| d % n == 0)
                );
                assert!((1..l).all(|n| n % a != 0 || n % b != 0));
            }
        }
        assert_eq!(lcm(factor(u64::MAX), factor(u64::MAX)), factor(u64::MAX));
    }

    #[test]
    fn pullback_equations_and_universal_behavior() {
        for f in 1..=10 {
            for g in 1..=10 {
                let (p, q) = legs(f, g);
                assert_eq!(
                    FactorCategory.compose(&factor(f), &p),
                    FactorCategory.compose(&factor(g), &q)
                );
                for x in 1..=30 {
                    for y in 1..=30 {
                        if f * x == g * y {
                            let factors = (1..=x.min(y))
                                .filter(|u| p.get() * u == x && q.get() * u == y)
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
        for f in [1, 2, 6, u64::MAX] {
            for g in [1, 2, 6, u64::MAX] {
                if f == g {
                    assert!(matches!(
                        FactorCategory.equalizer(&(), &factor(f), &factor(g)),
                        Some(Equalizer::Trivial)
                    ));
                } else {
                    assert!(
                        FactorCategory
                            .equalizer(&(), &factor(f), &factor(g))
                            .is_none()
                    );
                }
            }
        }
    }

    #[test]
    fn existing_root_reuse() {
        for (f, g, left, label) in [
            (6, 3, true, 2),
            (3, 6, false, 2),
            (1, 1, true, 1),
            (6, 6, true, 1),
        ] {
            let mut uf = UnionFind::new(FactorCategory);
            let a = uf.makeset(());
            let b = uf.makeset(());
            let root = if left { a } else { b };
            let child = if left { b } else { a };
            assert_eq!(
                uf.union(a.via(factor(f)), b.via(factor(g))),
                Ok(Merge::Linked(root))
            );
            assert_eq!(uf.find(child), (factor(label), root));
            assert_eq!(uf.find(root), (factor(1), root));
            assert_eq!(uf.len(), 2);
        }
    }

    #[test]
    fn fresh_root_creation() {
        for reverse in [false, true] {
            let mut uf = UnionFind::new(FactorCategory);
            let a = uf.makeset(());
            let b = uf.makeset(());
            let result = if reverse {
                uf.union(b.via(factor(4)), a.via(factor(6)))
            } else {
                uf.union(a.via(factor(6)), b.via(factor(4)))
            };
            let Ok(Merge::Fresh(c)) = result else {
                panic!("expected fresh root");
            };
            assert_ne!(c, a);
            assert_ne!(c, b);
            assert_eq!(uf.find(a), (factor(2), c));
            assert_eq!(uf.find(b), (factor(3), c));
            assert_eq!(uf.len(), 3);
        }
    }

    #[test]
    fn chained_unions_and_finds() {
        let mut uf = UnionFind::new(FactorCategory);
        let a = uf.makeset(());
        let b = uf.makeset(());
        let Ok(Merge::Fresh(c)) = uf.union(a.via(factor(6)), b.via(factor(4))) else {
            panic!("expected fresh root");
        };
        let d = uf.makeset(());
        assert_eq!(
            uf.union(c.via(factor(1)), d.via(factor(5))),
            Ok(Merge::Linked(d))
        );
        for _ in 0..3 {
            assert_eq!(uf.find(a), (factor(10), d));
            assert_eq!(uf.find(b), (factor(15), d));
            assert_eq!(uf.find(c), (factor(5), d));
        }
    }

    #[test]
    fn repeated_unions() {
        let mut uf = UnionFind::new(FactorCategory);
        let a = uf.makeset(());
        let b = uf.makeset(());
        uf.union(a.via(factor(6)), b.via(factor(4))).unwrap();
        let (_, c) = uf.find(a);
        for _ in 0..3 {
            assert_eq!(
                uf.union(a.via(factor(6)), b.via(factor(4))),
                Ok(Merge::Unchanged(c))
            );
            assert_eq!(
                uf.union(b.via(factor(4)), a.via(factor(6))),
                Ok(Merge::Unchanged(c))
            );
        }
        assert_eq!(uf.len(), 3);
    }

    #[test]
    fn contradictions_preserve_relationships() {
        let mut uf = UnionFind::new(FactorCategory);
        let a = uf.makeset(());
        let b = uf.makeset(());
        uf.union(a.via(factor(6)), b.via(factor(4))).unwrap();
        let (_, c) = uf.find(a);
        assert_eq!(
            uf.union(a.via(factor(1)), a.via(factor(2))),
            Err(Contradiction)
        );
        assert_eq!(
            uf.union(a.via(factor(1)), b.via(factor(1))),
            Err(Contradiction)
        );
        assert_eq!(uf.find(a), (factor(2), c));
        assert_eq!(uf.find(b), (factor(3), c));
        assert_eq!(uf.len(), 3);
    }

    #[test]
    #[should_panic(expected = "factor labels must be positive")]
    fn zero_rejected() {
        factor(0);
    }

    #[test]
    #[should_panic(expected = "factor composition overflow")]
    fn composition_overflow() {
        FactorCategory.compose(&factor(u64::MAX), &factor(2));
    }

    #[test]
    #[should_panic(expected = "factor LCM overflow")]
    fn lcm_overflow() {
        lcm(factor(u64::MAX), factor(2));
    }

    #[test]
    fn pullback_legs_fit_when_full_lcm_overflows() {
        let (p, q) = legs(u64::MAX, 2);
        assert_eq!((p, q), (factor(2), factor(u64::MAX)));
        assert_eq!(
            u128::from(u64::MAX) * u128::from(p.get()),
            2 * u128::from(q.get())
        );
        let mut uf = UnionFind::new(FactorCategory);
        let a = uf.makeset(());
        let b = uf.makeset(());
        let Ok(Merge::Fresh(c)) = uf.union(a.via(factor(u64::MAX)), b.via(factor(2))) else {
            panic!("expected representable pullback legs");
        };
        assert_eq!(uf.find(a), (p, c));
        assert_eq!(uf.find(b), (q, c));
        assert_eq!(uf.len(), 3);
    }

    #[test]
    #[should_panic(expected = "factor composition overflow")]
    fn path_product_overflow() {
        let mut uf = UnionFind::new(FactorCategory);
        let a = uf.makeset(());
        let b = uf.makeset(());
        let c = uf.makeset(());
        uf.union(a.via(factor(1)), b.via(factor(u64::MAX))).unwrap();
        uf.union(b.via(factor(1)), c.via(factor(2))).unwrap();
        uf.find(a);
    }

    #[test]
    fn term_product_overflow_precedes_partition_mutation() {
        let mut uf = UnionFind::new(FactorCategory);
        let a = uf.makeset(());
        let b = uf.makeset(());
        let c = uf.makeset(());
        uf.union(a.via(factor(1)), b.via(factor(u64::MAX))).unwrap();
        let rejected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            uf.union(a.via(factor(2)), c.via(factor(1)))
        }));
        let payload = rejected.expect_err("expected checked multiplication panic");
        let message = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or("");
        assert!(message.contains("factor composition overflow"));
        assert_eq!(uf.find(a), (factor(u64::MAX), b));
        assert_eq!(uf.find(c), (factor(1), c));
        assert_eq!(uf.len(), 3);
    }

    #[test]
    fn small_factor_unions_reconstruct_constraints() {
        for f in 1..=10u64 {
            for g in 1..=10u64 {
                let mut uf = UnionFind::new(FactorCategory);
                let a = uf.makeset(());
                let b = uf.makeset(());
                let merge = uf.union(a.via(factor(f)), b.via(factor(g))).unwrap();
                let (p, ra) = uf.find(a);
                let (q, rb) = uf.find(b);
                assert_eq!(ra, rb);
                assert_eq!(f * p.get(), g * q.get());
                let common = (1..=f * g).find(|n| n % f == 0 && n % g == 0).unwrap();
                assert_eq!(f * p.get(), common);
                assert_eq!(matches!(merge, Merge::Fresh(_)), f % g != 0 && g % f != 0);
                assert_eq!(
                    uf.len(),
                    if matches!(merge, Merge::Fresh(_)) {
                        3
                    } else {
                        2
                    }
                );
            }
        }
    }
}
