use crate::com::github::javaparser::ast::validator::postprocessors::*;
use java::lang::*;
use crate::com::github::javaparser::parse_result::ParseResult;
use crate::com::github::javaparser::parser_configuration::ParserConfiguration;
use crate::com::github::javaparser::processor::Processor;
use crate::com::github::javaparser::ast::node::Node;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::List;

/// A post processor that will call a collection of post processors.
pub struct PostProcessors {
	post_processors: List = ArrayList::new(),
}

impl PostProcessors {
	pub fn new(post_processors: &[Processor]) -> PostProcessors {
		let mut self_ = PostProcessors {
			..
		};

		self_.postProcessors.addAll(&Arrays::asList(post_processors));
		self_
	}

	pub fn get_post_processors(&self) -> List {
		return self.post_processors;
	}

	pub fn remove(&self, post_processor: &Processor) -> PostProcessors {
		if !self.post_processors.remove(post_processor) {
			return Err(AssertionError::new("Trying to remove a post processor that isn't there."));
		}
		return self;
	}

	pub fn replace(&self, old_processor: &Processor, new_processor: &Processor) -> PostProcessors {
		self.remove(old_processor)?;
		self.add(new_processor);
		return self;
	}

	pub fn add(&self, new_processor: &Processor) -> PostProcessors {
		self.post_processors.add(new_processor);
		return self;
	}

	pub fn post_process(&self, result: &ParseResult, configuration: &ParserConfiguration) {
		self.post_processors.forEach(|pp| pp.post_process(result, configuration));
	}
}