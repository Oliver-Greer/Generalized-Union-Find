//! Path compression Labeled Union Find implementation over a
//! category C with Limits/CoLimits.

use crate::category::{Category, Equalizer, Limits, Pullback};
use crate::types::{Contradiction, Id, Merge, Term};

enum Node<C: Category> {
    /// The root must store its object, which is sort of
    /// the classes' most general object.
    /// This is a bit of a gross hack, but there is no way in general to
    /// recover this information otherwise.
    Root(C::Object),
    /// A child represents the commutative triangle: `self = label ∘ parent`.
    /// The parent of this child can be found at index Id.
    Child(C::Arrow, Id),
}

pub struct UnionFind<C: Limits> {
    /// The category this UnionFind is parameterized over.
    cat: C,
    /// Parents vector containing either Child nodes or Roots.
    /// Stores the larger of `C::Object` and `(C::Arrow, Id)`
    /// so it is inefficient for large objects.
    parents: Vec<Node<C>>,
}

impl<C: Limits> UnionFind<C> {
    // -----------------
    // Public Interface
    // -----------------

    /// Creates a new [`UnionFind`] over category `C`.
    /// The parents vector starts out empty.
    /// If you want to preallocate for a specific number of nodes,
    /// use [`with_capacity`]
    pub fn new(cat: C) -> Self {
        UnionFind {
            cat,
            parents: Vec::new(),
        }
    }

    /// Creates a new [`UnionFind`] over category `C` with capacity
    /// `capacity` preallocated.
    pub fn with_capacity(cat: C, capacity: usize) -> Self {
        UnionFind {
            cat,
            parents: Vec::with_capacity(capacity),
        }
    }

    /// Returns the category [`UnionFind`] is parameterized over.
    pub fn category(&self) -> &C {
        &self.cat
    }

    /// Returns the number of nodes in the [`UnionFind`].
    pub fn len(&self) -> usize {
        self.parents.len()
    }

    /// Returns `true` when the [`UnionFind`] contains no nodes,
    /// otherwise returns false.
    pub fn is_empty(&self) -> bool {
        self.parents.is_empty()
    }

    /// Returns the object stored at `base`'s root.
    pub fn class_obj(&mut self, base: Id) -> &C::Object {
        let (_, root) = self.find(base);
        self.root_obj(root)
    }

    /// Creates a new class in the [`UnionFind`].
    /// The class stores object `obj` in category `C`.
    pub fn makeset(&mut self, obj: C::Object) -> Id {
        self.parents.push(Node::Root(obj));
        // is there a way of doing this based on compile time?
        // if cfg! doesnt work.
        Id((self.parents.len() - 1).try_into().unwrap())
    }

    /// Returns `(l, r)` such that `base = l ∘ r` with `r` being a root.
    /// Compresses with path splitting.
    pub fn find(&mut self, base: Id) -> (C::Arrow, Id) {
        self.find_from(base, None)
    }

    /// Assert that `term1 = term2`.
    ///
    /// Since `term1` and `term2` are of type [`crate::types::Term`],
    /// this means that `union` asserts `term1.label ∘ term1.id = term2.label ∘ term2.id`.
    pub fn union(
        &mut self,
        term1: Term<C::Arrow>,
        term2: Term<C::Arrow>,
    ) -> Result<Merge, Contradiction> {
        let (term1_composed_label, term1_root) = self.find_from(term1.id, Some(term1.label));
        let (term2_composed_label, term2_root) = self.find_from(term2.id, Some(term2.label));

        // Roots are different so union performs a pullback
        if term1_root != term2_root {
            let pullback = self
                .cat
                .pullback(
                    self.root_obj(term1_root),
                    &term1_composed_label,
                    self.root_obj(term2_root),
                    &term2_composed_label,
                )
                .ok_or(Contradiction)?;
            Ok(match pullback {
                // If left is limit we have b_root under a_root
                Pullback::LeftIsLimit(new_label) => {
                    self.hang_under(term2_root, new_label, term1_root);
                    Merge::Linked(term1_root)
                }
                // If left is limit we have a_root under b_root
                Pullback::RightIsLimit(new_label) => {
                    self.hang_under(term1_root, new_label, term2_root);
                    Merge::Linked(term2_root)
                }
                // otherwise we make a new object
                Pullback::NewLimit { obj, q1, q2 } => {
                    let new_node = self.makeset(obj);
                    self.hang_under(term1_root, q1, new_node);
                    self.hang_under(term2_root, q2, new_node);
                    Merge::NewRoot(new_node)
                }
            })
        }
        // Otherwise the roots are the same, and we need an equalizer.
        else {
            let equalizer = self
                .cat
                .equalizer(
                    self.root_obj(term1_root),
                    &term1_composed_label,
                    &term2_composed_label,
                )
                .ok_or(Contradiction)?;
            Ok(match equalizer {
                Equalizer::Trivial => Merge::Unchanged(term1_root),
                Equalizer::NewLimit { obj, e } => {
                    let w = self.makeset(obj);
                    self.hang_under(term1_root, e, w);
                    Merge::NewRoot(w)
                }
            })
        }
    }

    pub fn variatic_union(&mut self, terms: &[Term<C::Arrow>]) -> Merge {
        debug_assert!(terms.len() > 1);
        todo!()
    }

    // ----------------
    // Private Helpers
    // ----------------

    /// Returns the object in category `C` that a root Id stores.
    #[inline(always)]
    fn root_obj(&self, root: Id) -> &C::Object {
        match &self.parents[root.0 as usize] {
            Node::Root(obj) => obj,
            Node::Child(..) => panic!("not a root"),
        }
    }

    /// Mutable references to two different indices in the parents vec
    /// This function feels gross but idk.
    #[inline(always)]
    fn two_mut<T>(v: &mut [T], i: usize, j: usize) -> (&mut T, &mut T) {
        debug_assert_ne!(i, j);
        if i < j {
            let (lo, hi) = v.split_at_mut(j);
            (&mut lo[i], &mut hi[0])
        } else {
            let (lo, hi) = v.split_at_mut(i);
            (&mut hi[0], &mut lo[j])
        }
    }

    /// `find`, with the accumulator passed in.
    /// Returns `(acc ∘ l, r)`.
    /// Passing in a term's label means `union` never clones a stored label.
    #[inline(always)]
    fn find_from(&mut self, base: Id, acc: Option<C::Arrow>) -> (C::Arrow, Id) {
        let mut base = base;
        // start = acc ∘ base
        // acc stands for accumulator
        let mut acc = acc;
        loop {
            let parent = match &self.parents[base.0 as usize] {
                Node::Root(obj) => {
                    let acc = acc.unwrap_or_else(|| self.cat.identity(obj));
                    return (acc, base);
                }
                Node::Child(_, parent) => *parent,
            };
            // base != parent (only roots point at themselves), so both can be borrowed mutably.
            let (base_node, parent_node) =
                Self::two_mut(&mut self.parents, base.0 as usize, parent.0 as usize);
            let Node::Child(label, parent_slot) = base_node else {
                unreachable!()
            };
            // start = acc ∘ base = (acc ∘ label) ∘ parent. Uses label before it is composed.
            match &mut acc {
                Some(arr) => self.cat.compose_assign(arr, label),
                None => acc = Some(label.clone()),
            }
            if let Node::Child(parent_label, grand) = parent_node {
                // base = label ∘ parent = (label ∘ parent_label) ∘ grand
                self.cat.compose_assign(label, parent_label);
                *parent_slot = *grand;
            }
            base = parent;
        }
    }

    /// Sets `child`'s parent to `parent` with a label on the pointer of `label`.
    #[inline(always)]
    fn hang_under(&mut self, child: Id, label: C::Arrow, parent: Id) {
        self.parents[child.0 as usize] = Node::Child(label, parent);
    }
}
