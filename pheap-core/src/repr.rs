use std::hash::Hash;
use std::fmt::{Debug, Display};
use std::collections::HashMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PoolIndex(pub usize);

pub trait ReasonableKey : Hash + Eq + Clone + Default + Debug + Display {}
impl<T: Hash + Eq + Default + Clone + Default + Debug + Display> ReasonableKey for T {}

pub(crate) struct HeapNode<K, T>
where
    K: ReasonableKey,
{
    pub parent: Option<PoolIndex>,
    pub sibling: Option<PoolIndex>,
    pub child: Option<PoolIndex>,
    pub data: Option<T>, // Gets around default bound on T
    pub key: K,
    pub prio: isize
}

pub(crate) struct NodePool<K, T>
where
    K: ReasonableKey,
{
    pub inner: Vec<HeapNode<K, T>>,
    pub free: Vec<PoolIndex>
}

#[derive(Debug, Clone)]
pub enum HeapError<K>
where
    K: ReasonableKey,
{
    ExistingKey(K),
    MissingKey(K),
    EmptyHeap,
}

pub struct PairingHeap<K, T>
where
    K: ReasonableKey,
{
    pub(crate) pool: NodePool<K, T>,
    pub(crate) root: Option<PoolIndex>,
    pub(crate) key_map: HashMap<K, PoolIndex>,  
}
