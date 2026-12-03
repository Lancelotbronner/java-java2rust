use crate::com::github::javaparser::ast::node::Node;

/// Runs a validator on all nodes of a certain type.
pub struct SingleNodeTypeValidator<N> {
	r#type: java::lang::Class,
	validator: crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator,
}

impl<N> SingleNodeTypeValidator {
	pub fn new(r#type: &java::lang::Class, validator: &crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator) -> crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator {
		let mut self_ = SingleNodeTypeValidator {
			r#type: null,
			validator: null,
		};

		self_.type = r#type;
		self_.validator = validator;
		self_
	}

	pub fn accept(&self, node: &crate::com::github::javaparser::ast::node::Node, problem_reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) /* thrown(java.lang.IllegalArgumentException) */ {
		if self.r#type.isInstance(node) {
			self.validator.accept(&self.r#type.cast(node), problem_reporter);
		}
		node.find_all(self.r#type)?.forEach(|n| self.validator.accept(n, problem_reporter));
	}
}

impl<N> crate::com::github::javaparser::ast::validator::validator::Validator for SingleNodeTypeValidator<N> {}

impl<N> crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for SingleNodeTypeValidator<N> {}

impl<N> java::util::function::BiConsumer for SingleNodeTypeValidator<N> {}