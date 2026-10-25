use crate::com::github::javaparser::ast::expr::Expression;
use java::util::Optional;

/// Represents a node which has a scope expression that can be traversed/walked.
/// This unifies scope access for NodeWithScope and NodeWithOptionalScope.
pub trait NodeWithTraversableScope {
	/// @return the scope of this node, regardless of optionality.
	/// An optional scope is returned directly.
	/// A required scope is returned in an "Optional", but will never be empty.
	fn traverse_scope(&self) -> /* Java */ java::util::Optional /**/;
}