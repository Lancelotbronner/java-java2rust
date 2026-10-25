use crate::com::github::javaparser::ast::Node;

/// A node that can be public, protected, and/or private.
pub trait NodeWithAccessModifiers: com::github::javaparser::ast::node_types::modifiers::node_with_public_modifier::NodeWithPublicModifier, com::github::javaparser::ast::node_types::modifiers::node_with_private_modifier::NodeWithPrivateModifier, com::github::javaparser::ast::node_types::modifiers::node_with_protected_modifier::NodeWithProtectedModifier<N: com::github::javaparser::ast::node::Node> {}