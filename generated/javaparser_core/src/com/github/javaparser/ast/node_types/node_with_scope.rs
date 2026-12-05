use crate::com::github::javaparser::ast::node_types::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::expression::Expression;
use java::util::Optional;

/// Represents a node which has a required scope expression eg. field access (object.method).
pub trait NodeWithScope: NodeWithTraversableScope<N: Node> {
	fn get_scope(&self) -> Expression;

	fn set_scope(&self, scope: &Expression) -> N;

	fn traverse_scope(&self) -> Optional {
		return Optional::of(&self.get_scope());
	}
}