use crate::com::github::javaparser::ast::modifier::Keyword::FINAL;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers;

/// A node that can be final.
pub trait NodeWithFinalModifier: crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers<N: crate::com::github::javaparser::ast::node::Node> {
	/// @return true, if the modifier {@code final} is explicitly added to this node. If the node is implicitly final
	/// without an explicit modifier (e.g. records, and components of a record), this method should be overridden.
	fn is_final(&self) -> bool {
		return self.has_modifier(Keyword::Final);
	}

	fn set_final(&self, set: bool) -> N {
		return self.set_modifier(Keyword::Final, set);
	}
}