//! Module containing public traits for defining categories with Limits.
//!
//! We automatically support CoLimits as well.
//! TODO: Docuementation for pullbacks/equalizers, and examples

use std::fmt::Debug;

// ---------------------
// Category interface
// ---------------------

/// Category implementation that defines types for objects and arrows,
/// as well as identity and composition operators.
pub trait Category: Sized {
    type Object: Clone + PartialEq + Debug;
    type Arrow: Clone + PartialEq + Debug;

    /// For a give object `obj` return its identity arrow.
    ///
    /// We provide a helper function in [testing] that enforces that
    /// objects in the category have an associated identity arrow.
    fn identity(&self, obj: &Self::Object) -> Self::Arrow;

    /// Compose arrows `a` and `b`, returning a ∘ b.
    /// This operation must be associative.
    ///
    /// That is we require that `compose(a, compose(b, c)) = compose(compose(a, b), c)`.
    ///
    /// We provide a helper function in [testing] that enforces this property for
    /// a given vector of arrow samples.
    fn compose(&self, arr1: &Self::Arrow, arr2: &Self::Arrow) -> Self::Arrow;

    /// Same as `compose` but overrides in place.
    /// Saves an allocation when applicable.
    /// By default just falls through to `compose`.
    fn compose_assign(&self, arr1: &mut Self::Arrow, arr2: &Self::Arrow) -> () {
        *arr1 = self.compose(arr1, arr2);
    }
}

// ----------------
// Limits Interface
// ----------------

/// RightIsLimit and LeftIsLimit allows the union to pick a new root.
/// NewLimit allows the union to selectively call makeset.
pub enum Pullback<A, O> {
    RightIsLimit(A),
    LeftIsLimit(A),
    NewLimit { obj: O, q1: A, q2: A },
}

// pub enum WidePullback<'a, A, O> {
//     RightIsLimit(A),
//     LeftIsLimit(A),
//     NewLimit { obj: O, q1: &'a[A], q2: &'a[A] },
// }

/// An equalizer can only be either trivial (`Trivial`)
/// or non-trivial (`NewLimit`). `Trivial` means `f = g` already.
///
/// non-trivial means [`f = compose(l, g)`][Category::compose].
/// This could be done with a new root (`NewLimit`), or not exist at all.
pub enum Equalizer<A, O> {
    Trivial,
    NewLimit { obj: O, e: A },
}

//pub type WideEqualizer<A, O> = Equalizer<A, O>;

/// Limits api for defining pullbacks and equalizers.
/// A [pullback][Limits::pullback] solves the equation:
/// [`compose(arr1, obj1) = compose(arr2, obj2)`][Category::compose],
///
/// An [equalizer][Limits::equalizer] solves the equation:
/// [`compose(arr1, obj) = compose(arr2, obj)`][Category::compose].
pub trait Limits: Category {
    /// A [pullback][Limits::pullback] solves the equation:
    /// [`compose(arr1, obj1) = compose(arr2, obj2)`][Category::compose].
    /// It may not exist.
    fn pullback(
        &self,
        obj1: &Self::Object,
        arr1: &Self::Arrow,
        obj2: &Self::Object,
        arr2: &Self::Arrow,
    ) -> Option<Pullback<Self::Arrow, Self::Object>>;

    /// An [equalizer][Limits::equalizer] solves the equation:
    /// [`compose(arr1, obj) = compose(arr2, obj)`][Category::compose].
    /// It may not exist.
    fn equalizer(
        &self,
        obj: &Self::Object,
        arr1: &Self::Arrow,
        arr2: &Self::Arrow,
    ) -> Option<Equalizer<Self::Arrow, Self::Object>>;

    // A [wide_pullback][Limits::wide_pullback] is a generalization of the binary pullback.
    // It takes in a list of object arrow pairs and returns a unique object and a list of arrows.
    // The requirement on the input pairs is that they must form a wide cospan.
    // ie if each input arrow is some function f_i : A_i -> C, object C must be identical for all i.
    // fn wide_pullback(&self, pairs: &[(Self::Object, Self::Arrow)]) -> Option<WidePullback<Self::Arrow, Self::Object>>;

    // A [wide_equalizer][Limits::wide_equalizer] is a generalization of the binary equalizer.
    // It takes in a list of arrows pair and an object and returns a unique object and arrow.
    // If each input arrow is some function f_i : A -> C, objects A and C must be identical for all i.
    // fn wide_equalizer(&self, obj: Self::Object, arrows: &[Self::Arrow]) -> Option<WideEqualizer<Self::Arrow, Self::Object>>;
}

/// CoLimits api for defining pushouts and coequalizers.
/// A [pushout][`CoLimits::pushout`] solves the equation:
/// (compose(arr1, obj1) = compose(arr2, obj2)[Category::compose]
///
/// The difference between a [pushout][`CoLimits::pushout`] and a
/// [pullback][Limits::pullback] is that the arrows `arr1` and `arr2` go the other direction.
///
/// A [coequalizer][CoLimits::coequalizer] solves the equation:
/// [`compose(arr1, obj) = compose(arr2, obj)`][Category::compose].
///
/// Again the `arr1` and `arr2` face the opposite direction as in
/// [equalizer][Limits::equalizer]
pub trait CoLimits: Category {
    ///
    fn pushout(
        &self,
        obj1: &Self::Object,
        arr1: &Self::Arrow,
        obj2: &Self::Object,
        arr2: &Self::Arrow,
    ) -> Option<Pullback<Self::Arrow, Self::Object>>;

    ///
    fn coequalizer(
        &self,
        obj: &Self::Object,
        arr1: &Self::Arrow,
        arr2: &Self::Arrow,
    ) -> Option<Equalizer<Self::Arrow, Self::Object>>;
}

// -----------------------
// Implementation of C^op
// -----------------------

/// This is just the opposite category as C, sometimes denoted as C<sup>op</sup>
///
/// This will automatically work with the Union Find.
///
/// All that is required to is implement the [`CoLimits`] trait,
/// and construct the Union Find with
/// `UnionFind::new(Op(Something Implementing CoLimits Or Limits)`.
#[derive(Clone, Debug)]
pub struct Op<C>(pub C);

impl<C: Category> Category for Op<C> {
    // Op<C> has the same types for objects and arrows as C
    type Object = C::Object;
    type Arrow = C::Arrow;

    /// The identity Arrow in `Op<C>` is the same as the identity in `C`.
    /// This is true for all objects.
    fn identity(&self, obj: &Self::Object) -> Self::Arrow {
        self.0.identity(obj)
    }
    /// `arr1 ∘ arr2` in `Op<C>` is just `arr2 ∘ arr1` in `C`.
    /// In other words, arrows are just reversed in `Op<C>`.
    fn compose(&self, arr1: &Self::Arrow, arr2: &Self::Arrow) -> Self::Arrow {
        self.0.compose(arr2, arr1)
    }
}

impl<C: CoLimits> Limits for Op<C> {
    /// The `pullback` in `Op<C>` is the `pushout` in `C`
    fn pullback(
        &self,
        obj1: &C::Object,
        arr1: &C::Arrow,
        obj2: &C::Object,
        arr2: &C::Arrow,
    ) -> Option<Pullback<C::Arrow, C::Object>> {
        self.0.pushout(obj1, arr1, obj2, arr2)
    }

    /// The `equalizer` in `Op<C>` is the `coequalizer` in `C`
    fn equalizer(
        &self,
        obj: &C::Object,
        arr1: &C::Arrow,
        arr2: &C::Arrow,
    ) -> Option<Equalizer<C::Arrow, C::Object>> {
        self.0.coequalizer(obj, arr1, arr2)
    }
}

impl<C: Limits> CoLimits for Op<C> {
    /// The `pushout` in `Op<C>` is the `pullback` in `C`
    fn pushout(
        &self,
        obj1: &C::Object,
        arr1: &C::Arrow,
        obj2: &C::Object,
        arr2: &C::Arrow,
    ) -> Option<Pullback<C::Arrow, C::Object>> {
        self.0.pullback(obj1, arr1, obj2, arr2)
    }

    /// The `coequalizer` in `Op<C>` is the `equalizer` in `C`
    fn coequalizer(
        &self,
        obj: &C::Object,
        arr1: &C::Arrow,
        arr2: &C::Arrow,
    ) -> Option<Equalizer<C::Arrow, C::Object>> {
        self.0.equalizer(obj, arr1, arr2)
    }
}
