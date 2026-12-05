use crate::com::github::javaparser::*;
use crate::com::github::javaparser::ast::node::Node;

pub struct Processor;

impl Processor {
	/// Makes the parser do a post-parsing step before the result is returned to the user.
	pub fn post_process(&self, result: &ParseResult, configuration: &ParserConfiguration) {}

	/// Adds a pre-parsing step, which has access to the sourcecode through the innerProvider.
	pub fn pre_process(&self, inner_provider: &Provider) -> Provider {
		return inner_provider;
	}
}