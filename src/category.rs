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

    /// For a give object `obj` return it's identity arrow.
    /// We provide a testing interface in [`testing`] for making sure all 
    /// objects in the category have an associated identity arrow.
    fn identity(&self, obj: &Self::Object) -> Self::Arrow;
}