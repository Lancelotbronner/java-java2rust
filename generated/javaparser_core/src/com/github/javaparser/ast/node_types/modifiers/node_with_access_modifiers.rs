use crate::com::github::javaparser::ast::node_types::modifiers::*;
use crate::com::github::javaparser::ast::node::Node;

/// A node that can be public, protected, and/or private.
pub trait NodeWithAccessModifiers: NodeWithPublicModifier, NodeWithPrivateModifier, NodeWithProtectedModifier<N: Node> {}