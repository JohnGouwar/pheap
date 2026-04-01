use std::collections::{HashMap, HashSet};

use crate::repr::ReasonableKey;

use super::repr::{HeapError, HeapNode, NodePool, PairingHeap, PoolIndex};

impl<K, T> Default for HeapNode<K, T>
where
    K: ReasonableKey,
{
    fn default() -> Self {
        Self {
            parent: None,
            sibling: None,
            child: None,
            data: None,
            key: K::default(),
            prio: 0,
        }
    }
}

impl<K, T> HeapNode<K, T>
where
    K: ReasonableKey,
{
    pub fn new(data: T, key: K, prio: isize) -> Self {
        HeapNode {
            parent: None,
            sibling: None,
            child: None,
            data: Some(data),
            key,
            prio,
        }
    }
}

impl<K, T> PairingHeap<K, T>
where
    K: ReasonableKey,
{

    // link the heap fragment rooted at `low_index` become the parent of the heap
    // fragment rooted at `high_index`
    fn _link_nodes(&mut self, low_index: PoolIndex, high_index: PoolIndex) {
        debug_assert!(self.pool.get(low_index).prio <= self.pool.get(high_index).prio);
        debug_assert_ne!(low_index, high_index, "Cannot link a node with itself");
        let old_child_index = {
            let parent_ref = self.pool.get_mut(low_index);
            let tmp_child = parent_ref.child;
            parent_ref.child = Some(high_index);
            tmp_child
        };
        {
            let child_ref = self.pool.get_mut(high_index);
            child_ref.sibling = old_child_index;
            child_ref.parent = Some(low_index);
        };
        if let Some(ind) = old_child_index {
            self.pool.get_mut(ind).parent = Some(high_index)
        }
    }
    // insert the heap node at `new_pool_index` into the heap rooted at `root`,
    // setting the root if None
    fn _heap_insert(&mut self, new_pool_index: PoolIndex) {
        debug_assert!(
            self.pool.get(new_pool_index).parent.is_none(),
            "Inserted node should have no parent"
        );
        debug_assert!(
            self.pool.get(new_pool_index).sibling.is_none(),
            "Inserted node should have no siblings"
        );
        debug_assert!(
            self.pool.get(new_pool_index).child.is_none(),
            "Inserted node should have no child"
        );
        match self.root {
            Some(root_pool_index) => {
                debug_assert!(
                    self.pool.get(root_pool_index).parent.is_none(),
                    "Root should have no parent"
                );
                debug_assert!(
                    self.pool.get(root_pool_index).sibling.is_none(),
                    "Root should have no sibling"
                );
                let (low_index, high_index) =
                    if self.pool.get(root_pool_index).prio < self.pool.get(new_pool_index).prio {
                        (root_pool_index, new_pool_index)
                    } else {
                        self.root = Some(new_pool_index);
                        (new_pool_index, root_pool_index)
                    };
                self._link_nodes(low_index, high_index)
            }
            None => self.root = Some(new_pool_index),
        }
    }

    // Two-pass delete min from the heap
    fn _heap_delete_min(&mut self) -> PoolIndex {
        let root_pool_index = self.root.expect("Cannot delete_min on empty heap");
        debug_assert!(
            self.pool.get(root_pool_index).parent.is_none(),
            "Root should have no parent"
        );
        debug_assert!(
            self.pool.get(root_pool_index).sibling.is_none(),
            "Root should have no siblings"
        );
        let mut curr_ind = self.pool.get(root_pool_index).child;
        let mut child_inds = Vec::new();
        while let Some(child_ind) = curr_ind {
            curr_ind = self.pool.get(child_ind).sibling;
            let child_ref = self.pool.get_mut(child_ind);
            child_ref.sibling = None;
            child_ref.parent = None;
            child_inds.push(child_ind);
        }
        // Merge the child nodes into small pair heap fragments
        let mut paired_inds = Vec::new();
        for pair in child_inds.as_slice().chunks(2) {
            if pair.len() == 1 {
                paired_inds.push(pair[0]);
            } else if self.pool.get(pair[0]).prio < self.pool.get(pair[1]).prio {
                self._link_nodes(pair[0], pair[1]);
                paired_inds.push(pair[0]);
            } else {
                self._link_nodes(pair[1], pair[0]);
                paired_inds.push(pair[1]);
            }
        }
        // Merge paired fragments right to left
        let mut last_root = None;
        for ind in paired_inds.into_iter().rev() {
            match last_root {
                None => last_root = Some(ind),
                Some(root) => {
                    if self.pool.get(root).prio < self.pool.get(ind).prio {
                        self._link_nodes(root, ind);
                    } else {
                        self._link_nodes(ind, root);
                        last_root = Some(ind);
                    }
                }
            }
        }
        // clean up the old root
        if !last_root.is_none() {
            debug_assert!(
                self.pool.get(last_root.unwrap()).parent.is_none(),
                "New root should not have a parent"
            );
        }
        self.root = last_root;
        let old_root_ref = self.pool.get_mut(root_pool_index);
        old_root_ref.child = None;
        root_pool_index
    }

    // Decrease the cost of the node at `pool_index` by `delta` in the heap
    fn _heap_decrease_priority(&mut self, pool_index: PoolIndex, delta: isize) {
        let heap_root_index = self
            .root
            .expect("decrease_cost only makes sense in non-empty heaps");
        debug_assert!(
            self.pool.get(heap_root_index).parent.is_none(),
            "Root should have no parent"
        );
        debug_assert!(
            self.pool.get(heap_root_index).sibling.is_none(),
            "Root should have no sibling"
        );
        let new_prio = self.pool.get(pool_index).prio - delta;
        let (old_parent_ind, old_sibling_ind) = {
            let node_ref = self.pool.get_mut(pool_index);
            let tmp_parent = node_ref.parent;
            let tmp_sibiling = node_ref.sibling;
            node_ref.prio = new_prio;
            node_ref.parent = None;
            node_ref.sibling = None;
            (tmp_parent, tmp_sibiling)
        };
        // If the parent index is none, than the node is already the root
        if let Some(parent_ind) = old_parent_ind {
            {
                let parent_ref = self.pool.get_mut(parent_ind);
                match parent_ref.child {
                    Some(child_ind) => {
                        if child_ind == pool_index {
                            parent_ref.child = old_sibling_ind;
                        } else {
                            parent_ref.sibling = old_sibling_ind;
                        }
                    }
                    None => {
                        debug_assert!(
                            parent_ref.sibling.is_some(),
                            "If the parent has no child, it must have a sibling"
                        );
                        debug_assert_eq!(
                            parent_ref.sibling.unwrap(),
                            pool_index,
                            "If the parent has no child, it's sibling pool_index"
                        );
                        parent_ref.sibling = old_sibling_ind;
                    }
                }
            };
            if let Some(sibling_ind) = old_sibling_ind {
                self.pool.get_mut(sibling_ind).parent = Some(parent_ind);
            }
            // If the new_cost is still less than the root, make it a direct child
            if self.pool.get(heap_root_index).prio <= new_prio {
                self._link_nodes(heap_root_index, pool_index);
            }
            // otherwise make it the new root
            else {
                self._link_nodes(pool_index, heap_root_index);
                self.root = Some(pool_index);
            }
        } else {
            debug_assert_eq!(
                heap_root_index, pool_index,
                "If the node has no parent, it must be the heap root"
            )
        }
    }
    // Debugging function to print the state of the heap using a preorder traversal
    // Panics on loop discovered in heap
    fn _dump_heap(&self) {
        let root_index = self.root;
        let mut work_stack = Vec::new();
        work_stack.push((root_index, 0, "", 0));
        let mut visited = HashSet::<usize>::default();
        while let Some((opt_pool_index, depth, prefix, parent)) = work_stack.pop() {
            let mut line = String::from("");
            for _ in 0..depth {
                line.push_str(" | ");
            }
            line.push_str(prefix);
            if let Some(pool_index) = opt_pool_index {
                if visited.contains(&pool_index.0) {
                    let msg = format!(
                        "Loop encountered in dump heap, attempted to push {}{} of parent {} at depth {}",
                        prefix, pool_index.0, parent, depth,
                    );
                    panic!("{}", &msg);
                } else {
                    visited.insert(pool_index.0);
                }
                let cand_ref = self.pool.get(pool_index);

                line.push_str(&format!("[{}]: {}", pool_index.0, cand_ref.prio));
                work_stack.push((cand_ref.sibling, depth + 1, "*S*", pool_index.0));
                work_stack.push((cand_ref.child, depth + 1, "*C*", pool_index.0));
            } else {
                line.push_str("NULL")
            }
            println!("{}", line)
        }
    }


    /// Initialize a new PairingHeap
    pub fn new() -> Self {
        PairingHeap {
            pool: NodePool::new(),
            root: None,
            key_map: HashMap::default(),
        }
    }
    /// Get the number of elements in the heap
    pub fn len(&self) -> usize {
        self.pool.inner.len() - self.pool.free.len()
    }


    /// Insert `data` into the heap with keyed by `key` with priority `prio`
    /// returns `HeapError::DuplicateKey` if there is already an element associated
    /// with `key`
    pub fn insert(&mut self, key: K, data: T, prio: isize) -> Result<(), HeapError<K>> {
        let heap_node = HeapNode::new(data, key.clone(), prio);
        let ind = self.pool.insert(heap_node);
        match self.key_map.insert(key, ind) {
            None => Ok(self._heap_insert(ind)),
            // only need the extra clone in the error path
            Some(ind) => Err(HeapError::ExistingKey(self.pool.get(ind).key.clone())),
        }
    }

    /// Remove the minimum element of the heap, returns `HeapError::EmptyHeap`
    /// if run on an empty heap
    pub fn delete_min(&mut self) -> Result<(K, T, isize), HeapError<K>> {
        if self.root.is_none() {
            return Err(HeapError::EmptyHeap);
        }
        let min_ind = self._heap_delete_min();
        self.pool.remove(min_ind);
        let min_node = std::mem::take(self.pool.get_mut(min_ind));
        self.key_map.remove(&min_node.key);
        Ok((
            min_node.key,
            min_node.data.expect("Valid heap nodes always have data"),
            min_node.prio
        ))
    }

    /// Decrease the priority of the heap element associated with `key` by `delta`,
    /// returns `HeapError::EmptyHeap` if the heap is empty and `HeapError::MissingKey`
    /// if `key` is not associated with any element in the heap
    pub fn decrease_priority(&mut self, key: &K, delta: isize) -> Result<(), HeapError<K>> {
        if self.root.is_none() {
            return Err(HeapError::EmptyHeap);
        }
        match self.key_map.get(key) {
            Some(ind) => Ok(self._heap_decrease_priority(*ind, delta)),
            None => Err(HeapError::MissingKey(key.clone())),
        }
    }

    /// Remove the element associated with `key` from the heap, returns
    /// `HeapError::EmptyHeap` if the heap is empty and `HeapError::MissingKey`
    /// if `key` is not associated with any element in the heap
    pub fn delete(&mut self, key: &K) -> Result<(K, T, isize), HeapError<K>> {
        match self.root {
            None => Err(HeapError::EmptyHeap),
            Some(heap_root_index) => {
                let pool_index = self
                    .key_map
                    .get(key)
                    .ok_or(HeapError::MissingKey(key.clone()))?
                    .clone();
                if pool_index == heap_root_index {
                    self.delete_min()
                } else {
                    let delta =
                        self.pool.get(pool_index).prio - self.pool.get(heap_root_index).prio + 1;
                    // ensures this becomes the root of the tree
                    self._heap_decrease_priority(pool_index, delta);
                    self.delete_min()
                }
            }
        }
    }

    /// See the element at the top of the heap without removing it
    pub fn peek_min<'a>(&'a self) -> Option<(&'a K, &'a T, isize)> {
        self.root.map(|ind| {
            let node = self.pool.get(ind);
            let data = node
                .data
                .as_ref()
                .expect("Valid heap nodes always have data");
            let key = &node.key;
            (key, data, node.prio)
        })
    }
}

impl<K, T> Default for PairingHeap<K, T>
where
    K: ReasonableKey,
{
    /// Alias for `PairingHeap::new`
    fn default() -> Self {
        Self::new()
    }
}
