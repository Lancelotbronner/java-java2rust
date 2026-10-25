use crate::com::github::javaparser::ast::Modifier::Keyword::PRIVATE;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::nodeTypes::NodeWithModifiers;

/// A node that can be private.
pub trait NodeWithPrivateModifier: com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers<N: com::github::javaparser::ast::node::Node> {
	fn is_private(&self) -> bool {
		return self.has_modifier(Keyword::Private);
	}

	fn set_private(&self, set: bool) -> N {
		return self.set_modifier(Keyword::Private, set);
	}
}