use crate::com::github::javaparser::ast::modifier::Keyword::STRICTFP;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers;

/// A node that can be strictfp.
pub trait NodeWithStrictfpModifier: crate::com::github::javaparser::ast::node_types::node_with_modifiers::NodeWithModifiers<N: crate::com::github::javaparser::ast::node::Node> {
	fn is_strictfp(&self) -> bool {
		return self.has_modifier(Keyword::Strictfp);
	}

	fn set_strictfp(&self, set: bool) -> N {
		return self.set_modifier(Keyword::Strictfp, set);
	}
}