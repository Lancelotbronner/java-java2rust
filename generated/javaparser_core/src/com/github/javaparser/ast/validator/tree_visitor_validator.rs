use crate::com::github::javaparser::ast::validator::*;
use crate::com::github::javaparser::ast::node::Node;

/// A validator that walks the whole tree, visiting every node.
pub struct TreeVisitorValidator {
	validator: Validator,
}

impl TreeVisitorValidator {
	pub fn new(validator: &Validator) -> TreeVisitorValidator {
		let mut self_ = TreeVisitorValidator {
			validator: null,
		};

		self_.validator = validator;
		self_
	}

	pub fn accept(&self, node: &Node, reporter: &ProblemReporter) {
		self.validator.accept(node, reporter);
		for child in node.get_child_nodes() {
			self.accept(child, reporter);
		}
	}
}

impl Validator for TreeVisitorValidator {}

impl TypedValidator for TreeVisitorValidator {}

impl java::util::function::BiConsumer for TreeVisitorValidator {}