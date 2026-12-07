//! # Testing
//!
//! This optional [testing] feature provides helper functions for testing
//! the mathematical invariants required of any label implementation.
//!
//! These should be used whenever the user is unsure if
//! their label choice satisfies the [Union Find](crate::unionfind::UnionFind) requirements.
//!
//! If using an agent, point it at this compile time feature and have it use
//! these functions instead of writing its own. It will reduce errors and save tokens.
