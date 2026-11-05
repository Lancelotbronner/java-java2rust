use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::expression::Expression;
use java::util::Optional;

/// Represents a node which has a required scope expression eg. field access (object.method).
pub trait NodeWithScope: crate::com::github::javaparser::ast::node_types::node_with_traversable_scope::NodeWithTraversableScope<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_scope(&self) -> crate::com::github::javaparser::ast::expr::expression::Expression;

	fn set_scope(&self, scope: &crate::com::github::javaparser::ast::expr::expression::Expression) -> N;

	fn traverse_scope(&self) -> java::util::Optional {
		return Optional::of(&self.get_scope());
	}
}