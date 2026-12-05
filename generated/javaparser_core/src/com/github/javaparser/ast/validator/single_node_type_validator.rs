use crate::com::github::javaparser::ast::validator::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;

/// Runs a validator on all nodes of a certain type.
pub struct SingleNodeTypeValidator<N> {
	r#type: Class,
	validator: TypedValidator,
}

impl<N> SingleNodeTypeValidator {
	pub fn new(r#type: &Class, validator: &TypedValidator) -> SingleNodeTypeValidator {
		let mut self_ = SingleNodeTypeValidator {
			r#type: null,
			validator: null,
		};

		self_.type = r#type;
		self_.validator = validator;
		self_
	}

	pub fn accept(&self, node: &Node, problem_reporter: &ProblemReporter) /* thrown(java.lang.IllegalArgumentException) */ {
		if self.r#type.isInstance(node) {
			self.validator.accept(&self.r#type.cast(node), problem_reporter);
		}
		node.find_all(self.r#type)?.forEach(|n| self.validator.accept(n, problem_reporter));
	}
}

impl<N> Validator for SingleNodeTypeValidator<N> {}

impl<N> TypedValidator for SingleNodeTypeValidator<N> {}

impl<N> java::util::function::BiConsumer for SingleNodeTypeValidator<N> {}