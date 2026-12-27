//! Tree traversal utilities.

use crate::node::{AstNode, NodeId};

/// Traversal order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraversalOrder {
    PreOrder,
    PostOrder,
    BreadthFirst,
}

/// Tree traversal over an arena of nodes.
pub struct Traversal<'a> {
    arena: &'a [AstNode],
    root: NodeId,
    order: TraversalOrder,
}

impl<'a> Traversal<'a> {
    /// Create a new traversal.
    pub fn new(arena: &'a [AstNode], root: NodeId, order: TraversalOrder) -> Self {
        Self { arena, root, order }
    }

    /// Collect all node IDs in the specified order.
    pub fn collect(&self) -> Vec<NodeId> {
        match self.order {
            TraversalOrder::PreOrder => self.collect_preorder(),
            TraversalOrder::PostOrder => self.collect_postorder(),
            TraversalOrder::BreadthFirst => self.collect_bfs(),
        }
    }

    // Loops, not recursion: a deep tree must not overflow the stack. Each node
    // is visited once, so a hand-edited cycle cannot loop. Unknown ids are skipped.
    fn collect_preorder(&self) -> Vec<NodeId> {
        let mut result = Vec::new();
        let mut seen = vec![false; self.arena.len()];
        let mut stack = vec![self.root];
        while let Some(id) = stack.pop() {
            let i = id.as_u32() as usize;
            let Some(node) = self.arena.get(i) else {
                continue;
            };
            if std::mem::replace(&mut seen[i], true) {
                continue;
            }
            result.push(id);
            stack.extend(node.children.iter().rev());
        }
        result
    }

    fn collect_postorder(&self) -> Vec<NodeId> {
        let mut result = Vec::new();
        let mut seen = vec![false; self.arena.len()];
        let mut stack = vec![(self.root, false)];
        while let Some((id, done)) = stack.pop() {
            if done {
                result.push(id);
                continue;
            }
            let i = id.as_u32() as usize;
            let Some(node) = self.arena.get(i) else {
                continue;
            };
            if std::mem::replace(&mut seen[i], true) {
                continue;
            }
            stack.push((id, true));
            stack.extend(node.children.iter().rev().map(|&c| (c, false)));
        }
        result
    }

    fn collect_bfs(&self) -> Vec<NodeId> {
        let mut result = Vec::new();
        let mut seen = vec![false; self.arena.len()];
        let mut queue = std::collections::VecDeque::from([self.root]);
        while let Some(id) = queue.pop_front() {
            let i = id.as_u32() as usize;
            let Some(node) = self.arena.get(i) else {
                continue;
            };
            if std::mem::replace(&mut seen[i], true) {
                continue;
            }
            result.push(id);
            queue.extend(node.children.iter());
        }
        result
    }

    /// Returns the depth of the tree.
    pub fn depth(&self) -> usize {
        let mut level = vec![0; self.arena.len()];
        for id in self.collect_postorder() {
            let i = id.as_u32() as usize;
            let below = self.arena[i]
                .children
                .iter()
                .filter_map(|c| level.get(c.as_u32() as usize))
                .max();
            level[i] = 1 + below.copied().unwrap_or(0);
        }
        level.get(self.root.as_u32() as usize).copied().unwrap_or(0)
    }

    /// Count total nodes.
    pub fn node_count(&self) -> usize {
        self.collect_preorder().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builder::AstBuilder;

    fn build_tree() -> (AstBuilder, NodeId) {
        let mut b = AstBuilder::new();
        let root = b.module();
        let func = b.function("f");
        let block = b.block();
        let stmt = b.var_decl("x");
        b.add_child(root, func).unwrap();
        b.add_child(func, block).unwrap();
        b.add_child(block, stmt).unwrap();
        (b, root)
    }

    #[test]
    fn test_preorder() {
        let (b, root) = build_tree();
        let t = Traversal::new(b.arena(), root, TraversalOrder::PreOrder);
        let ids = t.collect();
        assert_eq!(ids.len(), 4);
        assert_eq!(ids[0], root);
    }

    #[test]
    fn test_postorder() {
        let (b, root) = build_tree();
        let t = Traversal::new(b.arena(), root, TraversalOrder::PostOrder);
        let ids = t.collect();
        assert_eq!(ids.len(), 4);
        // Leaf should come first in post-order
        assert_eq!(ids[0], b.arena().iter().find(|n| n.is_leaf()).unwrap().id);
    }

    #[test]
    fn test_bfs() {
        let (b, root) = build_tree();
        let t = Traversal::new(b.arena(), root, TraversalOrder::BreadthFirst);
        let ids = t.collect();
        assert_eq!(ids.len(), 4);
        assert_eq!(ids[0], root);
    }

    #[test]
    fn test_depth() {
        let (b, root) = build_tree();
        let t = Traversal::new(b.arena(), root, TraversalOrder::PreOrder);
        assert_eq!(t.depth(), 4);
    }

    #[test]
    fn test_node_count() {
        let (b, root) = build_tree();
        let t = Traversal::new(b.arena(), root, TraversalOrder::PreOrder);
        assert_eq!(t.node_count(), 4);
    }

    #[test]
    fn test_single_node() {
        let mut b = AstBuilder::new();
        let root = b.literal("42");
        let t = Traversal::new(b.arena(), root, TraversalOrder::PreOrder);
        assert_eq!(t.node_count(), 1);
        assert_eq!(t.depth(), 1);
    }
}
