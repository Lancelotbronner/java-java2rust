use crate::com::github::javaparser::ast::node::Node;
use java::util::function::BiConsumer;
use java::util::function::Predicate;

/// Runs a validator on all nodes of a certain type,
/// and adds a problem for all nodes that pass a condition.
pub struct SimpleValidator<N> {
	base: crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator,
}

impl<N> SimpleValidator {
	pub fn new(r#type: &java::lang::Class, condition: &java::util::function::Predicate, problem_supplier: &java::util::function::BiConsumer) -> crate::com::github::javaparser::ast::validator::simple_validator::SimpleValidator {
		let mut self_ = SimpleValidator {
			base: SingleNodeTypeValidator::new(r#type, |node, problem_reporter| {
		if condition.test(node) {
			problem_supplier.accept(node, problem_reporter);
		}
	}),
		};
		self_
	}
}

impl<N> crate::com::github::javaparser::ast::validator::validator::Validator for SimpleValidator<N> {}

impl<N> crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for SimpleValidator<N> {}

impl<N> java::util::function::BiConsumer for SimpleValidator<N> {}