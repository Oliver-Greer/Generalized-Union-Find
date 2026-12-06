//! Public types for use in the [Union Find](crate::unionfind::UnionFind).

use crate::category::Category;

// `Id` is a `u32` by default but is a `u64` if the [`bigids`] feature is enabled.
#[cfg(not(feature = "bigids"))]
type Id = u32;
#[cfg(feature = "bigids")]
type Id = u64;

/// A [`Term`] is stored in the [Union Find](crate::unionfind::UnionFind)
/// and consists of a [label](crate::category::Category::Arrow) and an [`Id`].
/// By default an [`Id`] is a `u32`, but users can 
/// extend (ids)[`Id`] to `u64` by using the optional [`bigids`] feature 
/// if their usecase requires it.
pub struct Term<C: Category> {
    /// The arrow that asserts a commutative relationship 
    /// between `id` and its parent in the [Union Find](crate::unionfind::UnionFind) forest.
    /// The relationship can be thought of as asserting: label ∘ parent = id
    /// where ∘ is the [C::compose](crate::category::Category::compose) operation.
    pub label: C::Arrow,
    pub id: Id,
}