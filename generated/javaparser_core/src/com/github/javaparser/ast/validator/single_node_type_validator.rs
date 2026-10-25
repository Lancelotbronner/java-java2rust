use crate::com::github::javaparser::ast::Node;

/// Runs a validator on all nodes of a certain type.
pub struct SingleNodeTypeValidator<N> {
	type_: /* Java */ java::lang::Class /**/,
	validator: com::github::javaparser::ast::validator::typed_validator::TypedValidator,
}

impl<N> SingleNodeTypeValidator {
	pub fn new(type_: &/* Java */ java::lang::Class /**/, validator: &com::github::javaparser::ast::validator::typed_validator::TypedValidator) -> com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator {
		self.type = type_;
		self.validator = validator;
	}

	pub fn accept(&self, node: &com::github::javaparser::ast::node::Node, problem_reporter: &com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		if self.type_.isInstance(node) {
			self.validator.accept(&self.type_.cast(node), problem_reporter);
		}
		node.find_all(self.type_).forEach(|n| self.validator.accept(n, problem_reporter));
	}
}

impl<N> com::github::javaparser::ast::validator::validator::Validator for SingleNodeTypeValidator<N> {}

impl<N> com::github::javaparser::ast::validator::typed_validator::TypedValidator for SingleNodeTypeValidator<N> {}

impl<N> /* Java */ java::util::function::BiConsumer /**/ for SingleNodeTypeValidator<N> {}