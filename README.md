# A Categorical View of Union Find

This rust library provides a generic labeled union find template over categories with pullbacks and equalizers or pushouts and co-equalizers. As far as we are aware, this is a generalization of every algebra that can be efficiently represented by a path compressing union find.

For use we assume familiarity with basic union find, and some knowledge of category theory, although we ourselves are not math wizards so don't expect anything too advanced!

For a description of plain union find see[^1]. For a introduction to category theory that covers everything we use (and more) we recommend[^2] and [^3].

## Background

A labeled union find is just like a plain union find, except every parent id is extended with an associated label. The label generally is interpreted as a description of the directed relationship from child to parent. Another way of thinking about this is the following: If a normal union find represents a spanning forest of a graph, a labeled union find represents a spanning forest of a weighted directed graph.

However this description may give the impression that this structure is more general than it is in reality. Because we are after path compression on `find`, and the `union` operation may re-root arbitrarily, there are restrictions of what algebras these labels can form.

The labeled union find structure has the potential to be useful in many tools. Two interesting possible usages include SMT solving and abstract interpretation.[^4] There are many more. Unfortunately, common knowledge tells us that labeled union find only works if the labels satisfy the group axioms. This, while useful, would be quite the limitation. Thankfully this turns out not to be the case.

In his blog post Monus, Factor, and Thinning Union Finds[^5], Philip Zucker shows many examples of union find labels that do not form a group, and even proposes a categorical view of labeled union finds near the end where ids are morphisms and union performs a pullback (he extends this to E-Graph modulo theories, but this is only one possible application). This library manifests and extends his work.

For a more in depth conceptual overview of the concepts used here see [EXPLANATION.md](EXPLANATION.md)


[^1]: [Disjoint-set data structure](https://en.wikipedia.org/wiki/Disjoint-set_data_structure)
[^2]: [Basic Category Theory](https://arxiv.org/abs/1612.09375)
[^3]: [Limits in Category Theory](https://en.wikipedia.org/wiki/Limit_(category_theory))
[^4]: [Relational Abstractions Based on Labeled Union-Find](https://www.normalesup.org/~dlesbre/files/publications/2025-pldi-relational-abstractions-labeled-uf-with-appendices.pdf)
[^5]: [Monus, Factor, and Thinning Union Finds](https://www.philipzucker.com/thin_monus_uf/)
