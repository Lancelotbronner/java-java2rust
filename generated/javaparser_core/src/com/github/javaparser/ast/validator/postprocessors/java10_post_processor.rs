use crate::com::github::javaparser::ParseResult;
use crate::com::github::javaparser::ParserConfiguration;
use crate::com::github::javaparser::Processor;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::expr::ClassExpr;
use crate::com::github::javaparser::ast::r#type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::r#type::VarType;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::List;

/// Processes the generic AST into a Java 10 AST and validates it.
pub struct Java10PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::post_processors::PostProcessors,
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}

impl Java10PostProcessor {
	init {
	    FORBIDEN_PARENT_CONTEXT_TO_DETECT_POTENTIAL_VAR_TYPE.addAll(Arrays.asList(ClassExpr.class));
	}

	pub fn new() -> crate::com::github::javaparser::ast::validator::postprocessors::java10_post_processor::Java10PostProcessor {
		let mut self_ = Java10PostProcessor {
			base: crate::com::github::javaparser::ast::validator::postprocessors::post_processors::PostProcessors::new(),
			var_node_creator: null,
		};

		self_.add(self_.var_node_creator);
		self_
	}
}

static FORBIDEN_PARENT_CONTEXT_TO_DETECT_POTENTIAL_VAR_TYPE: java::util::List = ArrayList::new();