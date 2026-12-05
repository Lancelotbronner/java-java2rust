use crate::com::github::javaparser::ast::node_types::modifiers::*;
use crate::com::github::javaparser::ast::modifier::Keyword::PROTECTED;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers;

/// A node that can be protected.
pub trait NodeWithProtectedModifier: NodeWithModifiers<N: Node> {
	fn is_protected(&self) -> bool {
		return self.has_modifier(Keyword::Protected);
	}

	fn set_protected(&self, set: bool) -> N {
		return self.set_modifier(Keyword::Protected, set);
	}
}