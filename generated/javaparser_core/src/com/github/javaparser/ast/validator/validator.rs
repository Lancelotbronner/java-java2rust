use crate::com::github::javaparser::ast::Node;

/// A validator that can be run on a node to check for semantic errors.
/// It is fully up to the implementor how to do this.
pub trait Validator: com::github::javaparser::ast::validator::typed_validator::TypedValidator {
	/// @param node the node that wants to be validated
	/// @param problemReporter when found, validation errors can be reported here
	fn accept(&self, node: &com::github::javaparser::ast::node::Node, problem_reporter: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter);
}