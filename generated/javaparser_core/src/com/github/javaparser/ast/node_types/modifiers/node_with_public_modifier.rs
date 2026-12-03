use crate::com::github::javaparser::ast::modifier::Keyword::PUBLIC;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers;

/// A node that can be public.
pub trait NodeWithPublicModifier: crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers<N: crate::com::github::javaparser::ast::node::Node> {
	fn is_public(&self) -> bool {
		return self.has_modifier(Keyword::Public);
	}

	fn set_public(&self, set: bool) -> N {
		return self.set_modifier(Keyword::Public, set);
	}
}