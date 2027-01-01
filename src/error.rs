//! Errors.

use crate::node::NodeId;

/// Why a tree operation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AstError {
    /// No node has this id.
    UnknownNode(NodeId),
    /// The node already has a parent.
    HasParent(NodeId),
    /// The link would make the node its own ancestor.
    Cycle(NodeId),
}

impl std::fmt::Display for AstError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownNode(id) => write!(f, "unknown node {}", id.as_u32()),
            Self::HasParent(id) => write!(f, "node {} already has a parent", id.as_u32()),
            Self::Cycle(id) => write!(f, "node {} would be its own ancestor", id.as_u32()),
        }
    }
}

impl std::error::Error for AstError {}
