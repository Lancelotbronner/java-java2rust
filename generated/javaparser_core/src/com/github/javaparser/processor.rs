use crate::com::github::javaparser::ast::Node;

pub struct Processor;

impl Processor {
	/// Makes the parser do a post-parsing step before the result is returned to the user.
	pub fn post_process(&self, result: &com::github::javaparser::parse_result::ParseResult, configuration: &com::github::javaparser::parser_configuration::ParserConfiguration) {}

	/// Adds a pre-parsing step, which has access to the sourcecode through the innerProvider.
	pub fn pre_process(&self, inner_provider: &com::github::javaparser::provider::Provider) -> com::github::javaparser::provider::Provider {
		return inner_provider;
	}
}