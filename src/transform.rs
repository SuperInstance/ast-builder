//! AST transformation utilities.

use crate::builder::AstBuilder;
use crate::error::AstError;
use crate::node::{NodeId, NodeKind};
use crate::traversal::{Traversal, TraversalOrder};

/// A transformation that can modify an AST.
pub trait Transform {
    /// Transform a node. Returns the (possibly new) node ID.
    fn transform(&self, builder: &mut AstBuilder, id: NodeId) -> NodeId;
}

/// Replaces the value of every literal in the subtree, in place.
pub struct ReplaceLiterals {
    pub new_value: String,
}

impl Transform for ReplaceLiterals {
    fn transform(&self, builder: &mut AstBuilder, id: NodeId) -> NodeId {
        let ids = Traversal::new(builder.arena(), id, TraversalOrder::PreOrder).collect();
        for n in ids {
            if let Some(node) = builder.get_mut(n) {
                if let NodeKind::Literal { value } = &mut node.kind {
                    value.clone_from(&self.new_value);
                }
            }
        }
        id
    }
}

/// Puts the children of a function that has no block into a new block.
/// The function keeps its id, so its parent still points at it.
pub struct EnsureBlock;

impl Transform for EnsureBlock {
    fn transform(&self, builder: &mut AstBuilder, id: NodeId) -> NodeId {
        let Some(node) = builder.get(id) else {
            return id;
        };
        if !node.is_function()
            || node
                .children
                .iter()
                .any(|&c| matches!(builder.get(c).map(|n| &n.kind), Some(NodeKind::Block)))
        {
            return id;
        }
        let block = builder.block();
        let children = match builder.get_mut(id) {
            Some(f) => std::mem::replace(&mut f.children, vec![block]),
            None => return id,
        };
        for &child in &children {
            if let Some(c) = builder.get_mut(child) {
                c.parent = Some(block);
            }
        }
        if let Some(b) = builder.get_mut(block) {
            b.parent = Some(id);
            b.children = children;
        }
        id
    }
}

/// Apply a transform to a node.
pub fn apply_transform(
    builder: &mut AstBuilder,
    root: NodeId,
    transform: &dyn Transform,
) -> NodeId {
    transform.transform(builder, root)
}

/// Deep-clone a subtree from one builder into another, returning the new root ID.
///
/// An unknown id, or a node reached twice, is an error. `target` is then unchanged.
pub fn deep_clone(
    target: &mut AstBuilder,
    source: &AstBuilder,
    id: NodeId,
) -> Result<NodeId, AstError> {
    let mut seen = std::collections::HashSet::new();
    let mut stack = vec![id];
    let mut order = Vec::new();
    while let Some(old) = stack.pop() {
        let node = source.get(old).ok_or(AstError::UnknownNode(old))?;
        if !seen.insert(old) {
            return Err(AstError::HasParent(old));
        }
        order.push(node);
        stack.extend(node.children.iter().rev());
    }
    let mut new_ids = std::collections::HashMap::new();
    for node in &order {
        new_ids.insert(node.id, target.alloc(node.kind.clone()));
    }
    for node in &order {
        for child in &node.children {
            target.add_child(new_ids[&node.id], new_ids[child])?;
        }
    }
    Ok(new_ids[&id])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replace_literals() {
        let mut b = AstBuilder::new();
        let lit = b.literal("0");
        let id_node = b.ident("x");
        let binop = b.binary_op("+");
        b.add_child(binop, lit).unwrap();
        b.add_child(binop, id_node).unwrap();

        let transform = ReplaceLiterals {
            new_value: "1".into(),
        };
        let new_lit = transform.transform(&mut b, lit);
        let node = b.get(new_lit).unwrap();
        assert!(matches!(&node.kind, NodeKind::Literal { value } if value == "1"));
    }

    #[test]
    fn test_replace_preserves_non_literal() {
        let mut b = AstBuilder::new();
        let id_node = b.ident("x");
        let transform = ReplaceLiterals {
            new_value: "1".into(),
        };
        let result = transform.transform(&mut b, id_node);
        assert_eq!(result, id_node);
    }

    #[test]
    fn test_deep_clone() {
        let mut b = AstBuilder::new();
        let root = b.module();
        let func = b.function("f");
        b.add_child(root, func).unwrap();

        let mut b2 = AstBuilder::new();
        let cloned = deep_clone(&mut b2, &b, root).unwrap();
        assert_eq!(b2.get(cloned).unwrap().child_count(), 1);
    }

    #[test]
    fn test_apply_transform() {
        let mut b = AstBuilder::new();
        let lit = b.literal("old");
        let transform = ReplaceLiterals {
            new_value: "new".into(),
        };
        let result = apply_transform(&mut b, lit, &transform);
        let node = b.get(result).unwrap();
        if let NodeKind::Literal { value } = &node.kind {
            assert_eq!(value, "new");
        }
    }

    #[test]
    fn test_ensure_block() {
        let mut b = AstBuilder::new();
        let func = b.function("f");
        let stmt = b.var_decl("x");
        b.add_child(func, stmt).unwrap();

        let transform = EnsureBlock;
        let new_func = transform.transform(&mut b, func);
        let node = b.get(new_func).unwrap();
        // Should have wrapped in a block
        assert_eq!(node.child_count(), 1);
    }
}
