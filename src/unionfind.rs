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
    /// Stores the larger of `C::Object` and (C::Arrow, Id)
    /// so it is inefficient for large objects.
    parents: Vec<Node<C>>,
}

impl<C: Limits> UnionFind<C> {
    pub fn new(cat: C) -> Self {
        UnionFind {
            cat,
            parents: Vec::new(),
        }
    }

    pub fn category(&self) -> &C {
        &self.cat
    }

    pub fn len(&self) -> usize {
        self.parents.len()
    }

    pub fn is_empty(&self) -> bool {
        self.parents.is_empty()
    }

    pub fn makeset(&mut self, obj: C::Object) -> Id {
        self.parents.push(Node::Root(obj));
        Id((self.parents.len() - 1) as u32)
    }

    #[inline(always)]
    fn root_obj(&self, root: Id) -> &C::Object {
        match &self.parents[root.0 as usize] {
            Node::Root(obj) => obj,
            Node::Child(..) => panic!("not a root"),
        }
    }

    /// Returns `(l, r)` such that `base = l ∘ r` with `r` being a root.
    /// Compresses with path splitting.
    #[inline(always)]
    pub fn find(&mut self, base: Id) -> (C::Arrow, Id) {
        self.find_from(base, None)
    }

    /// Mutable references to two different slots.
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
            let (base_node, parent_node) = Self::two_mut(&mut self.parents, base.0 as usize, parent.0 as usize);
            let Node::Child(label, parent_slot) = base_node else { unreachable!() };
            // start = acc ∘ base = (acc ∘ label) ∘ parent. Uses label before it is shortened.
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

    /// Returns the object stored at `base`'s root.
    #[inline(always)]
    pub fn class_obj(&mut self, base: Id) -> &C::Object {
        let (_, root) = self.find(base);
        self.root_obj(root)
    }

    #[inline(always)]
    fn hang_under(&mut self, child: Id, label: C::Arrow, parent: Id) {
        self.parents[child.0 as usize] = Node::Child(label, parent);
    }

    /// Assert that `a = b`.
    ///
    /// Since `a` and `b` are of type [`crate::types::Term`],
    /// this means that `union` asserts `a.label ∘ a.id = b.label ∘ b.id`.
    pub fn union(&mut self, a: Term<C::Arrow>, b: Term<C::Arrow>) -> Result<Merge, Contradiction> {
        let (f, a_root) = self.find_from(a.id, Some(a.label));
        let (g, b_root) = self.find_from(b.id, Some(b.label));

        // Roots are different so union performs a pullback
        if a_root != b_root {
            let pullback = self
                .cat
                .pullback(self.root_obj(a_root), &f, self.root_obj(b_root), &g)
                .ok_or(Contradiction)?;
            Ok(match pullback {
                // If left is limit we have b_root under a_root
                Pullback::LeftIsLimit(new_label) => {
                    self.hang_under(b_root, new_label, a_root);
                    Merge::Linked(a_root)
                }
                Pullback::RightIsLimit(new_label) => {
                    self.hang_under(a_root, new_label, b_root);
                    Merge::Linked(b_root)
                }
                Pullback::NewLimit { obj, q1, q2 } => {
                    let new_node = self.makeset(obj);
                    self.hang_under(a_root, q1, new_node);
                    self.hang_under(b_root, q2, new_node);
                    Merge::Fresh(new_node)
                }
            })
        }
        // Otherwise the roots are the same, and we need an equalizer.
        else {
            let equalizer = self
                .cat
                .equalizer(self.root_obj(a_root), &f, &g)
                .ok_or(Contradiction)?;
            Ok(match equalizer {
                Equalizer::Trivial => Merge::Unchanged(a_root),
                Equalizer::NewLimit { obj, e } => {
                    let w = self.makeset(obj);
                    self.hang_under(a_root, e, w);
                    Merge::Fresh(w)
                }
            })
        }
    }
}
