use crate::com::github::javaparser::ast::modifier::Keyword::ABSTRACT;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers;

/// A node that can be abstract.
pub trait NodeWithAbstractModifier: crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers<N: crate::com::github::javaparser::ast::node::Node> {
	fn is_abstract(&self) -> bool {
		return self.has_modifier(Keyword::Abstract);
	}

	fn set_abstract(&self, set: bool) -> N {
		return self.set_modifier(Keyword::Abstract, set);
	}
}