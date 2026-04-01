use super::repr::{ReasonableKey, HeapNode, NodePool, PoolIndex};

impl<K, T> NodePool<K, T>
where
    K: ReasonableKey,
{
    pub fn new() -> Self {
        NodePool {
            inner: Vec::new(),
            free: Vec::new()
        }
    }
    // SAFTEY: All unsafe blocks access self.pool through a pool index, the only
    // way to create a PoolIndex is through insert
    pub fn insert(&mut self, node: HeapNode<K, T>) -> PoolIndex {
        if self.free.len() > 0 {
            let ind = self.free.pop().unwrap();
            unsafe { *self.inner.get_unchecked_mut(ind.0) = node };
            ind
        } else {
            self.inner.push(node);
            PoolIndex(self.inner.len()-1)
        }
    }
    pub fn get<'a>(&'a self, ind: PoolIndex) -> &'a HeapNode<K, T> {
        unsafe { self.inner.get_unchecked(ind.0) }
    }
    pub fn get_mut<'a>(&'a mut self, ind: PoolIndex) -> &'a mut HeapNode<K, T> {
        unsafe { self.inner.get_unchecked_mut(ind.0) }
    }

    // This moves the index to the free list, allowing the index to be
    // overwritten however, this does not invalidate existing heap indices, that
    // is up to the ParingHeap (i.e., a removed heap node should not have any
    // pointers to it)
    pub fn remove(&mut self, ind: PoolIndex) {
        self.free.push(ind)
    }
}
