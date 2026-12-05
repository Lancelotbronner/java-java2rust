use crate::com::github::javaparser::ast::node_types::*;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::expression::Expression;
use java::util::Optional;

/// Represents a node which has an optional scope expression eg. method calls (object.method()).
pub trait NodeWithOptionalScope: NodeWithTraversableScope<N: Node> {
	fn get_scope(&self) -> Optional;

	fn set_scope(&self, scope: &Expression) -> N;

	fn remove_scope(&self) -> N;

	fn traverse_scope(&self) -> Optional {
		return self.get_scope();
	}
}