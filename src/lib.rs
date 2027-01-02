//! # AST Builder
//!
//! Typed AST construction with visitor pattern and tree traversal.

pub mod builder;
pub mod error;
pub mod node;
pub mod transform;
pub mod traversal;
pub mod visitor;

pub use builder::AstBuilder;
pub use error::AstError;
pub use node::{AstNode, NodeId, NodeKind};
pub use transform::Transform;
pub use traversal::Traversal;
pub use visitor::Visitor;

/// Compiles and runs the README's examples as tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
