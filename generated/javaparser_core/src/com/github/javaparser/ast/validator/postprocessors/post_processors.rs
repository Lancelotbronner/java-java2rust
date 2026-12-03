use crate::com::github::javaparser::parse_result::ParseResult;
use crate::com::github::javaparser::parser_configuration::ParserConfiguration;
use crate::com::github::javaparser::processor::Processor;
use crate::com::github::javaparser::ast::node::Node;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::List;

/// A post processor that will call a collection of post processors.
pub struct PostProcessors {
	post_processors: java::util::List,
}

impl PostProcessors {
	pub fn new(post_processors: &[crate::com::github::javaparser::processor::Processor]) -> crate::com::github::javaparser::ast::validator::postprocessors::post_processors::PostProcessors {
		let mut self_ = PostProcessors {
			post_processors: null,
		};

		self_.postProcessors.addAll(&Arrays::asList(post_processors));
		self_
	}

	pub fn get_post_processors(&self) -> java::util::List {
		return self.post_processors;
	}

	pub fn remove(&self, post_processor: &crate::com::github::javaparser::processor::Processor) -> crate::com::github::javaparser::ast::validator::postprocessors::post_processors::PostProcessors {
		if !self.post_processors.remove(post_processor) {
			return Err(AssertionError::new("Trying to remove a post processor that isn't there."));
		}
		return self;
	}

	pub fn replace(&self, old_processor: &crate::com::github::javaparser::processor::Processor, new_processor: &crate::com::github::javaparser::processor::Processor) -> crate::com::github::javaparser::ast::validator::postprocessors::post_processors::PostProcessors {
		self.remove(old_processor)?;
		self.add(new_processor);
		return self;
	}

	pub fn add(&self, new_processor: &crate::com::github::javaparser::processor::Processor) -> crate::com::github::javaparser::ast::validator::postprocessors::post_processors::PostProcessors {
		self.post_processors.add(new_processor);
		return self;
	}

	pub fn post_process(&self, result: &crate::com::github::javaparser::parse_result::ParseResult, configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) {
		self.post_processors.forEach(|pp| pp.post_process(result, configuration));
	}
}