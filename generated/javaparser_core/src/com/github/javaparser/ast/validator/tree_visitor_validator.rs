use crate::com::github::javaparser::ast::node::Node;

/// A validator that walks the whole tree, visiting every node.
pub struct TreeVisitorValidator {
	validator: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl TreeVisitorValidator {
	pub fn new(validator: &crate::com::github::javaparser::ast::validator::validator::Validator) -> crate::com::github::javaparser::ast::validator::tree_visitor_validator::TreeVisitorValidator {
		let mut self_ = TreeVisitorValidator {
			validator: null,
		};

		self_.validator = validator;
		self_
	}

	pub fn accept(&self, node: &crate::com::github::javaparser::ast::node::Node, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		self.validator.accept(node, reporter);
		for child in node.get_child_nodes() {
			self.accept(child, reporter);
		}
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for TreeVisitorValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for TreeVisitorValidator {}

impl java::util::function::BiConsumer for TreeVisitorValidator {}