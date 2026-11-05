use crate::com::github::javaparser::ast::modifier::Keyword::PRIVATE;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers;

/// A node that can be private.
pub trait NodeWithPrivateModifier: crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers<N: crate::com::github::javaparser::ast::node::Node> {
	fn is_private(&self) -> bool {
		return self.has_modifier(Keyword::Private);
	}

	fn set_private(&self, set: bool) -> N {
		return self.set_modifier(Keyword::Private, set);
	}
}