use crate::com::github::javaparser::ast::node::Node;

/// A node that can be public, protected, and/or private.
pub trait NodeWithAccessModifiers: crate::com::github::javaparser::ast::node_types::modifiers::node_with_public_modifier::NodeWithPublicModifier, crate::com::github::javaparser::ast::node_types::modifiers::node_with_private_modifier::NodeWithPrivateModifier, crate::com::github::javaparser::ast::node_types::modifiers::node_with_protected_modifier::NodeWithProtectedModifier<N: crate::com::github::javaparser::ast::node::Node> {}