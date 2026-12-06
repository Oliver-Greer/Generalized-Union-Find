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