use crate::com::github::javaparser::ast::modifier::Keyword::STATIC;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers;

/// A node that can be static.
pub trait NodeWithStaticModifier: crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers<N: crate::com::github::javaparser::ast::node::Node> {
	/// @return true, if the modifier {@code static} is explicitly added to this node. If the node is implicitly static
	/// without an explicit modifier (e.g. nested records), this method should be overridden.
	fn is_static(&self) -> bool {
		return self.has_modifier(Keyword::Static);
	}

	fn set_static(&self, set: bool) -> N {
		return self.set_modifier(Keyword::Static, set);
	}
}