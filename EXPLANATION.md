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

* Let A, B, and C be some unknown arrows from some shared source object X in ob(C) to some other objects X', Y', Z' in ob(C).
* Let f and g be known arrows between objects in ob(C).
* Then there is a commutative relationship between arrow compositions that says that:
  - f ∘ A = B
  - g ∘ A = C

Or in plain English: applying A then f will go to the same place as B and applying A then g will go to the same place as C. 

This says nothing about how many objects there actually are in this category (in fact in many examples there is just one), but it does say something about the diagram we are enforcing. For ease of visualization let's assume we have the maximum number of objects possible. Then we are enforcing the following commutative diagram:
<p align="center">
<img width="388" height="287" alt="diagram" src="https://github.com/user-attachments/assets/fab0cb9f-8c42-4541-80df-5e16668bcb8f" />
</p>

This means at minimum, the source of B, A, and C must all be the object X, the destination of C and g must both be Z', the destination of B and f must both be Y', and the destination of A, and the source of f and g must all be X'. Of course, X, X', Y', and Z' could all be the same object (or only X and X' are the same, or only X and Y', etc), but in every case we know at minimum the above diagram holds.

Note that the choice to say an edge label arrow f between nodes B and A means "traverse A then f and you get to the same place as traversing B" is arbitrary. We could just as easily say it means "traverse B then f and you get to the same place as traversing A", we just get a different diagram. If you choose the other interpretation some different interesting facts fall out. More on that later.

Note also that we are enforcing an interesting invariant here. All of our unknown arrows (the union find nodes) have the same source object in our category. There is no other interpretation. After all we are representing commutative arrow compositions; those compositions must by definition start from the same place.

Now that we know how to *interpret* what a tree means in this framework we are ready to discuss what `find` and `union` mean in categorical terms.

### Makeset



### Find

`find` is almost disappointingly simple in this formulation so there isn't much to say. In fact, when we path compress along a path in this union find all we are doing is composing arrows and storing the new composition. We find that pictures are the best way to illustrate these sorts of things, so here we go. Imagine we run `find(C)` on the following tree:

<p align="center">
  <img width="76" height="202" alt="tree2" src="https://github.com/user-attachments/assets/41f09160-4d0c-4eed-970c-060b95521c55" />
</p>

We know that path compression will result in this tree:

<p align="center">
 <img width="202" height="122" alt="drawing" src="https://github.com/user-attachments/assets/416dfa59-9656-45b1-849a-503c8ba24f0f" />
</p>

But what does this mean for the commutative diagram? Not much. We go from this:

<p align="center">
  <img width="526" height="269" alt="diagram" src="https://github.com/user-attachments/assets/ef1a15be-67e0-4791-84c4-f9c702c426a5" />
</p>

To this:
<p align="center">
  <img width="329" height="245" alt="diagram" src="https://github.com/user-attachments/assets/36c99e3f-1c09-4d2d-bb62-75b906911eff" />
</p>

If you think about it this is exactly what we want. `find` shouldn't change anything about the meaning of the tree; it's purely a performance optimization.

What may be more useful to us is what `find(C)` returns. We are asking a question that's sort of the same as "what commutative arrow composition after taking the root arrow A arrives in the same place as taking C?" So we want to return a tuple with the first element being label compositions, and the second element being the root. In the case of `find(C)` this would be `(f ∘ g, A)`, which means f ∘ g ∘ A = C. Looking at the path compressed diagram above we can see that this is correct.

### Union

The `union` operation is where this interpretation of a union find gets very interesting and the category theory baggage starts to earn its keep. At it's core, `union` simply asserts a new commutative path. For example `union(f: C::Arrow, A: usize, g: C::Arrow, B: usize)` is just asserting that f ∘ A = g ∘ B. It gets hairy when one realizes that this *isn't always possible* to represent in the union find forest. The natural question then becomes "when is it possible?" Lets use a simple example to explore this. We have two trees:

<p align="center">
  <img width="180" height="122" alt="tree3 (1)" src="https://github.com/user-attachments/assets/58f7949f-1fca-4a4b-84a9-bed838eeaf91" />
</p>

These trees describe the following diagram (it's drawn this way for a reason):

<p align="center">
 <img width="758" height="556" alt="diagram" src="https://github.com/user-attachments/assets/1b7524dd-f2a3-4fc7-b7d4-5b1e313665fe" />
</p>

Now let's call `union(h: C::Arrow, D: usize, k: C::Arrow, B: usize)` which asserts that h ∘ D = k ∘ B. This is asserting the following diagram, which may not be possible to store directly (dotted lines are implied, not stored):

<p align="center">
 <img width="778" height="552" alt="diagram" src="https://github.com/user-attachments/assets/2cda021e-778b-4e36-8628-baf9fd324d71" />
</p>

The first thing that happens is that we call `find` on `D` and `B`. This let's us substitute in f ∘ A for B and g ∘ C for D, giving an assertion (h ∘ g) ∘ C = (k ∘ f) ∘ A and the implied diagram:

<p align="center">
 <img width="734" height="527" alt="diagram" src="https://github.com/user-attachments/assets/7ed33d7e-7bc9-4412-9960-393d5a54369e" />
</p>

We are now tasked with the following problem: find a diagram that consists of only triangular commutative sub-diagrams out of the shared source, such that all morphisms (arrows) in the above diagram are implied.

For the group union find case this is trivial; since all label arrows have an inverse, we can simply draw an arrow from the destination of A to the destination of C, labeled with (h ∘ g)<sup> -1</sup> ∘ (k ∘ f). We could also choose the other direction.

For labels that do not have inverses, like factor union find, it isn't as simple. It is possible however if we give the union find the ability to create new nodes during union (`makeset`). Then we could compute the pullback of (h ∘ g) and (k ∘ f). This would give us the following diagram:

<p align="center">
  <img width="755" height="537" alt="diagram" src="https://github.com/user-attachments/assets/6da9dff7-732f-407d-82fe-af841a88afab" />
</p>

Here the new node is E, and it must be unique up to a unique isomorphism (this is important because it covers the group case too, where there are two correct answers).

## Conclusion

In general we have shown that labels that form categories with pullbacks can have their limits stored in a labeled union find. This general construction covers group union find, factor union find, thinning union find, as well as many other interesting cases.

In the `examples/` folder we have a number of examples of using this library, including versions of group union find and factor union find. We've also included the description of each of these in categorical terms. Keep in mind that the actual library does not use the traits shown above.
