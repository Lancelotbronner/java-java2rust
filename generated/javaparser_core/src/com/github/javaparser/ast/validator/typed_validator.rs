use crate::com::github::javaparser::parse_result::ParseResult;
use crate::com::github::javaparser::parser_configuration::ParserConfiguration;
use crate::com::github::javaparser::processor::Processor;
use crate::com::github::javaparser::ast::node::Node;
use java::util::function::BiConsumer;

/// A validator that validates a known node type.
pub trait TypedValidator: BiConsumer<N: crate::com::github::javaparser::ast::node::Node> {
	/// @param node            the node that wants to be validated
	/// @param problemReporter when found, validation errors can be reported here
	fn accept(&self, node: N, problem_reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter);

	fn processor(&self) -> crate::com::github::javaparser::processor::Processor {
		return Anon::new();
	}
}

struct Anon;

impl Anon {
	pub fn post_process(&self, result: &crate::com::github::javaparser::parse_result::ParseResult, configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) {
		result.get_result().ifPresent(|node| self.accept(node as N, ProblemReporter::new(|problem| result.get_problems().add(problem))));
	}
}