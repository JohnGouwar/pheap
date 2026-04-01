mod pool;
mod repr;
mod heap;
mod error;
/// An implementation of pairing heaps from:
/// Fredman, M. L., Sedgewick, R., Sleator, D. D., & Tarjan, R. E. (1986).
/// The pairing heap: A new form of self-adjusting heap. Algorithmica, 1(1), 111-129.

pub use crate::repr::{PairingHeap, HeapError, ReasonableKey};
