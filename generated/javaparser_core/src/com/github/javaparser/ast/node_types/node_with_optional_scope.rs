use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::expression::Expression;
use java::util::Optional;

/// Represents a node which has an optional scope expression eg. method calls (object.method()).
pub trait NodeWithOptionalScope: crate::com::github::javaparser::ast::node_types::node_with_traversable_scope::NodeWithTraversableScope<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_scope(&self) -> java::util::Optional;

	fn set_scope(&self, scope: &crate::com::github::javaparser::ast::expr::expression::Expression) -> N;

	fn remove_scope(&self) -> N;

	fn traverse_scope(&self) -> java::util::Optional {
		return self.get_scope();
	}
}