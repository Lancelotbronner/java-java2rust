use crate::com::github::javaparser::ast::Node;
use java::util::function::BiConsumer;
use java::util::function::Predicate;

/// Runs a validator on all nodes of a certain type,
/// and adds a problem for all nodes that pass a condition.
pub struct SimpleValidator<N>;

impl<N> SimpleValidator {
	pub fn new(type_: &/* Java */ java::lang::Class /**/, condition: &/* Java */ java::util::function::Predicate /**/, problem_supplier: &/* Java */ java::util::function::BiConsumer /**/) -> com::github::javaparser::ast::validator::simple_validator::SimpleValidator {
		super(type_, |node, problem_reporter| {
			if condition.test(node) {
				problem_supplier.accept(node, problem_reporter);
			}
		});
	}
}

impl<N> com::github::javaparser::ast::validator::validator::Validator for SimpleValidator<N> {}

impl<N> com::github::javaparser::ast::validator::typed_validator::TypedValidator for SimpleValidator<N> {}

impl<N> /* Java */ java::util::function::BiConsumer /**/ for SimpleValidator<N> {}