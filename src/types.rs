//! Public types for use in the [Union Find](crate::unionfind::UnionFind).

/// [`Id`] is a `u32` by default but is a `u64` if the [`bigids`] feature is enabled.
#[cfg(not(feature = "bigids"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Id(pub u32);
#[cfg(feature = "bigids")]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Id(pub u64);

impl Id {
    /// `a.via(f)` returns the [`Term`] `f ∘ a`.
    /// This is just a convenient constructor for Terms.
    /// TODO: Maybe `first` or something is a better name?
    /// want something that is more "morphism"/"arrow" centric.
    pub fn via<A>(self, f: A) -> Term<A> {
        Term { label: f, id: self }
    }
}

/// A [`Term`] is stored in the [Union Find](crate::unionfind::UnionFind)
/// and consists of a [label](crate::category::Category::Arrow) and an [`Id`].
/// By default an [`Id`] is a `u32`, but users can
/// extend [`Id`] to `u64` by using the optional [`bigids`] feature
/// if their usecase requires it.
/// 
/// Term here might be an imprecise term (hehe), its motivated by egraph stuff
#[derive(Clone, Debug)]
pub struct Term<A> {
    /// The arrow that asserts a commutative relationship
    /// between `id` and its parent in the [Union Find](crate::unionfind::UnionFind) forest.
    /// The relationship can be thought of as asserting: label ∘ parent = id
    /// where ∘ is the [C::compose](crate::category::Category::compose) operation.
    pub label: A,
    pub id: Id,
}

/// Struct representing a contradiction on a [`union`][crate::unionfind::UnionFind::union]
/// operation.
///
/// This means that the asserted diagram is fundamentally incompatible with
/// the existing implied diagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contradiction;

/// [`Merge`] reports what a successful [`union`](crate::unionfind::UnionFind::union)
/// operation actually accomplished.
/// 
/// Unchanged means the asserted diagram is already represented exactly.
/// 
/// Linked means a one args root was hung under the other, but a fresh id was not created.
/// 
/// Fresh means a new id was created and both roots (args) were hung under it. (this is a bad name?)
///
/// This is useful information for many applications that use Labeled Union Find.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Merge {
    /// [`union`][crate::unionfind::UnionFind::union] asserted
    /// a diagram that was already implied, so nothing changed.
    Unchanged(Id),
    /// One existing root was linked under the other.
    ///
    /// [`Merge::Linked`] is the new root.
    Linked(Id),
    /// A fresh root was created above the old root(s).
    ///
    /// [`Merge::Fresh`] is the new root.
    Fresh(Id),
}
