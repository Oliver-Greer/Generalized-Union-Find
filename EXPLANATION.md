## Overview

This document outlines the concepts behind this union find library. It does not show the actual trait implementations used, nor does it provide any formal proofs of the various ideas. It is intended purely as a reference for understanding the how to *interpret* the union find.

## The Basic Idea

### How to Interpret a Tree

Before we can get to the operations and what they mean, we have to explain how to even interpret what this union find is storing.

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
<sub><sup>There are some lurking mathematical details here that are not mentioned, but those are not important.</sup></sub>

Imagine now that we make a union find that stores arrows and objects in some category C:

```rust
pub struct UnionFind<C: Category> {
  pub category: C,
  /// `objects` contains all the various known objects in C.
  objects: Vec<C::Obj>,
  /// `parents` contains known arrows of type `C::Arrow`.
  /// and unknown arrows of type `usize`.
  /// known arrows are edge labels and usize's are nodes.
  parents: Vec<Option<usize, C::Arrow>>,
}
```

The `parents` vector may seem strange. What we are doing is representing unknown arrows as type `usize` because they have "unknown" ids, and known arrows as type `C::Arrow`. One can think of the unknown arrows as nodes, and known arrows as edge labels. In this formulation a tree that looks like this:
<p align="center">
  <img width="202" height="122" alt="tree" src="https://github.com/user-attachments/assets/2dd5b290-259a-4eb7-ba47-df561ad289da" />
</p>
Is really saying the following:

* Let A, B, and C be some known arrows from some known object X in ob(C) to some other known objects X', Y', Z' in ob(C).
* Let f and g be unknown arrows between unknown objects in ob(C).
* Then there is a commutative relationship between arrow compositions that says that:
  - f ∘ B = A
  - g ∘ C = A

Or in plain English: applying B then f will go to the same place as A and applying C then g will also go to the same place as A. 

This is *really weird*. This says nothing about how many objects there actually are in this category (in fact in many examples there is just one), but it does say something about the diagram we are enforcing. For ease of visualization let's assume we have the maximum number of objects possible. Then we are enforcing the following commutative diagram:
<p align="center">
<img width="405" height="269" alt="diagram" src="https://github.com/user-attachments/assets/24cc658b-42f2-4616-9815-27d4c202a93a" />
</p>

This means at minimum, the source of B, A, and C must all be the object X, the destination of C and the source of g must both be Z', the destination of B and the source of f must both be Y', and the destination of A, f, and g must all be X'. Of course, X, X', Y', and Z' could all be the same object (or only X and X' are the same, or only X and Y', etc), but in every case we know at minimum the above diagram holds.

Note that the choice to say an edge label arrow f between nodes B and A means "traverse B then f and you get to the same place as traversing A" is arbitrary. We could just as easily say it means "traverse f then B and you get to the same place as traversing A", we just get a different diagram. If you choose the other interpretation some different interesting facts fall out. More on that later.

Note also that we are enforcing an interesting invariant here. All of our known arrows (the union find nodes) have the same source object in our category. There is no other interpretation. After all we are representing commutative arrow compositions; those compositions must by definition start from the same place.

Now that we know how to *interpret* what a tree means in this framework we are ready to discuss what `find` and `union` mean in categorical terms. This might seem like an odd choice, but we address `makeset` last.

### Find

`find` is almost disappointingly simple in this formulation so there isn't much to say. In fact, when we path compress along a path in this union find all we are doing is composing arrows and storing the new composition. We find that pictures are the best way to illustrate these sorts of things, so here we go. Imagine we run `find(C)` on the following tree:

<p align="center">
  <img width="76" height="202" alt="tree2" src="https://github.com/user-attachments/assets/41f09160-4d0c-4eed-970c-060b95521c55" />
</p>

We know that path compression will result in this tree:

<p align="center">
 <img width="197" height="122" alt="tree3" src="https://github.com/user-attachments/assets/f16a0059-18a5-41ad-87c7-6e30598de21e" />
</p>

But what does this mean for the commutative diagram? Not much. In fact both represent the following diagram:

<p align="center">
  <img width="349" height="239" alt="diagram2" src="https://github.com/user-attachments/assets/45846bd4-bbbd-42bd-b0b8-65c24fd2c84a" />
</p>

If you think about it this is exactly what we want. `find` shouldn't change anything about the meaning of the tree; it's purely a performance optimization. You could argue we are drawing a new arrow from the bottom right to the top left with the label g ∘ f, but really it's the same thing.

What may be more useful to us is what `find(C)` returns. We are asking a question that's sort of the same as "what commutative arrow composition after taking arrow C arrives in the same place as A?" So we want to return a tuple with the first element being label compositions, and the second element being the root. In the case of `find(C)` this would be `(g ∘ f, A)`, which means g ∘ f ∘ C = A. This is correct.

### Union

The `union` operation is where this interpretation of a union find gets very interesting and the category theory baggage starts to earn its keep. At it's core, `union` simply asserts a new commutative path. For example `union(f: C::Arrow, A: usize, g: C::Arrow, B: usize)` is just asserting that f ∘ A = g ∘ B. It gets hairy when one realizes that this *isn't always possible*. The natural question then becomes "when is it possible?" Lets use a simple example to explore this. We have two trees:

<p align="center">
  <img width="180" height="122" alt="tree3 (1)" src="https://github.com/user-attachments/assets/58f7949f-1fca-4a4b-84a9-bed838eeaf91" />
</p>

These trees describe the following diagram:

<p align="center">
 
</p>
