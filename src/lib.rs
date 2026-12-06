

// ------------------
// Public library api
// ------------------

pub mod category;
pub mod types;
pub use crate::unionfind::UnionFind;

// TODO: Uncomment the below. Only commented out for rust analyzer
//#[cfg(feature = "testing")]
pub mod testing;


// -------------------
// Private internal mods
// -------------------
mod unionfind;