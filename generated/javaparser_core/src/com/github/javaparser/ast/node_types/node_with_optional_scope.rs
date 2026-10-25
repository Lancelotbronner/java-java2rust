use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::expr::Expression;
use java::util::Optional;

/// Represents a node which has an optional scope expression eg. method calls (object.method()).
pub trait NodeWithOptionalScope: com::github::javaparser::ast::node_types::node_with_traversable_scope::NodeWithTraversableScope<N: com::github::javaparser::ast::node::Node> {
	fn get_scope(&self) -> /* Java */ java::util::Optional /**/;

	fn set_scope(&self, scope: &com::github::javaparser::ast::expr::expression::Expression) -> N;

	fn remove_scope(&self) -> N;

	fn traverse_scope(&self) -> /* Java */ java::util::Optional /**/ {
		return self.get_scope();
	}
}