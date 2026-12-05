use crate::com::github::javaparser::ast::validator::*;
use java::lang::*;
use crate::com::github::javaparser::ast::node::Node;
use java::util::function::BiConsumer;
use java::util::function::Predicate;

/// Runs a validator on all nodes of a certain type,
/// and adds a problem for all nodes that pass a condition.
pub struct SimpleValidator<N> {
	base: SingleNodeTypeValidator,
}

impl<N> SimpleValidator {
	pub fn new(r#type: &Class, condition: &Predicate, problem_supplier: &BiConsumer) -> SimpleValidator {
		SimpleValidator {
			base: SingleNodeTypeValidator::new(r#type, |node, problem_reporter| {
		if condition.test(node) {
			problem_supplier.accept(node, problem_reporter);
		}
	}),
		}
	}
}

impl<N> Validator for SimpleValidator<N> {}

impl<N> TypedValidator for SimpleValidator<N> {}

impl<N> BiConsumer for SimpleValidator<N> {}