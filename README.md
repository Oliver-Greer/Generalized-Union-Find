# A Categorical View of Union Find

This rust library provides a generic labeled union find template over categories with pullbacks and equalizers or pushouts and co-equalizers. As far as we are aware, this is a generalization of every algebra that can be efficiently represented by a path compressing union find.

For use we assume familiarity with basic union find, and some knowledge of category theory, although we ourselves are not math wizards so don't expect anything too advanced!

For a description of plain union find see[^1]. For a introduction to category theory that covers everything we use (and more) we recommend[^2].

## Background

A labeled union find is just like a plain union find, except every parent id is extended with an associated label. The label generally is interpreted as a description of the directed relationship from child to parent. Another way of thinking about this is the following: If a normal union find represents a spanning forest of a graph, a labeled union find represents a spanning forest of a weighted directed graph.

However this description may give the impression that this structure is more general than it is in reality. Because we are after path compression on `find`, and the `union` operation may re-root arbitrarily, there are restrictions of what algebras these labels can form.

The labeled union find structure has the potential to be useful in many tools. Two interesting possible usages include SMT solving and abstract interpretation.[^3] There are many more. Unfortunately, common knowledge tells us that labeled union find only works if the labels satisfy the group axioms. This, while useful, would be quite the limitation. Thankfully this turns out not to be the case.

In his blog post Monus, Factor, and Thinning Union Finds[^4], Philip Zucker shows many examples of union find labels that do not form a group, and even proposes a categorical view of labeled union finds near the end where ids are morphisms and union performs a pullback (he extends this to E-Graph modulo theories, but this is only one possible application). This library manifests and extends his work.

## The Idea

Imagine we have some category named X. X has some collection of *objects* ob(X), and some collection of *arrows* X(x, y) where x and y are objects in ob(X). The collection of *arrows* has some notion of composition that is associative, and there is some notion of an identity arrow for each object. In rust code we can write this as the following trait:

```rust
pub trait Category {
  /// ob(X)
  type Obj: Clone + Eq;
  /// X(x, y)
  type Arrow: Clone + Eq;

  /// For any object in Category return the identity arrow.
  /// The identity is an arrow that goes from obj to obj.
  fn identity(&self, obj: &Self::Obj) -> Self::Arrow;

  /// For any two arrows, return the composition g ∘ f
  /// This operation must be associative.
  fn compose(&self, g: &Self::Arrow, f: &Self::Arrow) -> Self::Arrow;
}
```



[^1]: [Disjoint-set data structure](https://en.wikipedia.org/wiki/Disjoint-set_data_structure)
[^2]: [Basic Category Theory](https://arxiv.org/abs/1612.09375)
[^3]: [Relational Abstractions Based on Labeled Union-Find](https://www.normalesup.org/~dlesbre/files/publications/2025-pldi-relational-abstractions-labeled-uf-with-appendices.pdf)
[^4]: [Monus, Factor, and Thinning Union Finds](https://www.philipzucker.com/thin_monus_uf/)
