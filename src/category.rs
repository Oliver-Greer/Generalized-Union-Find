//! module containing public traits for defining categories with Limits
//! that are compatible with our unionfind.
//!
//! We support thin categories as a first class consideration, so
//! implementations that only store data at the root do not waste space
//! with labels anywhere else.

// ---------------------
// Category interface
// ---------------------

/// Category implementation that defines types for objects and arrows,
/// as well as identity and composition operators.
pub trait Category {
    type Object: Clone;
    type Arrow: Clone;

    /// For a give object `obj` return its identity arrow.
    ///
    /// We provide a helper method in [testing] that enforces that
    /// objects in the category have an associated identity arrow.
    fn identity(&self, obj: &Self::Object) -> Self::Arrow;

    /// Compose arrows `a` and `b`, returning a ∘ b.
    /// This operation must be associative.
    ///
    /// That is we require that `compose(a, compose(b, c)) = compose(compose(a, b), c)`.
    ///
    /// We provide a helper method in [testing] that enforces this property for
    /// a given vector of arrow samples.
    fn compose(&self, a: &Self::Arrow, b: &Self::Arrow) -> Self::Arrow;
}

// ----------------
// Limits Interface
// ----------------

// A pullback must be an enum to have the 
// union operation furfill its duties.
// RightIsLimit and LeftIsLimit allows the union to pick a new root.
// NewLimit allows the union to selectively call makeset.
// This way the user doesnt need to know about the uf implementation.
enum Pullback<A, O> {
    RightIsLimit(A),
    LeftIsLimit(A),
    NewLimit { obj: O, q1: A, q2: A },
}


// Similar reasoning here to pullback.
// The difference is that an equalizer can 
// only be either trivial (Trivial) or non-trivial (NewLimit).
// trivial means f = g already.
// non-trivial means f = compose(l, g), 
// which could be done with a new root, or not exist at all.
enum Equalizer<A, O> {
    Trivial,
    NewLimit { obj: O, e: A },
}


/// Limits api for defining pullbacks and equalizers.
/// A (pullback)[`Limits::pullback`] solves the equation: 
/// (compose(arr1, obj1) = compose(arr2, obj2))[`Category::compose`],
///
/// A (equalizer)[`Limits::equalizer`] solves the equation:
/// (compose(arr1, obj) = compose(arr2, obj))[`Category::compose`].
pub trait Limits<C: Category> {
    fn pullback(
        &self,
        obj1: C::Object,
        arr1: C::Arrow,
        obj2: C::Object,
        arr2: C::Arrow,
    ) -> Option<Pullback<C::Arrow, C::Object>>;

    fn equalizer(
        &self,
        obj: C::Object,
        arr1: C::Arrow,
        arr2: C::Arrow,
    ) -> Option<Equalizer<C::Arrow, C::Object>>;
}
