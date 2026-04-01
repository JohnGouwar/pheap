use super::repr::{HeapError, ReasonableKey};
use std::error::Error;
use std::fmt::Display;

impl<K> Display for HeapError<K>
where
    K: ReasonableKey,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HeapError::ExistingKey(k) => {
                write!(f, "Attempted to insert already existing key: {}", k)
            }
            HeapError::MissingKey(k) => write!(f, "Attempted to access non-existent key: {}", k),
            HeapError::EmptyHeap => write!(f, "Attempted to delete from an empty heap"),
        }
    }
}

impl<K: ReasonableKey> Error for HeapError<K> {}
