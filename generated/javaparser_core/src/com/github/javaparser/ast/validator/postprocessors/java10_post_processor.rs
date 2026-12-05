use crate::com::github::javaparser::ast::validator::postprocessors::*;
use crate::com::github::javaparser::parse_result::ParseResult;
use crate::com::github::javaparser::parser_configuration::ParserConfiguration;
use crate::com::github::javaparser::processor::Processor;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::expr::class_expr::ClassExpr;
use crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::r#type::var_type::VarType;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::List;

/// Processes the generic AST into a Java 10 AST and validates it.
pub struct Java10PostProcessor {
	base: PostProcessors,
	var_node_creator: Processor = Anon::new(),
}

impl Java10PostProcessor {
	// init {  // Rust has no static initializer
	// 	crate::com::github::javaparser::ast::validator::postprocessors::java10_post_processor::FORBIDEN_PARENT_CONTEXT_TO_DETECT_POTENTIAL_VAR_TYPE.addAll(&Arrays::asList(java::lang::class_of::<ClassExpr>()));
	// }

	pub fn new() -> Java10PostProcessor {
		let mut self_ = Java10PostProcessor {
			base: PostProcessors::new(),
			..
		};

		self_.add(self_.var_node_creator);
		self_
	}
}

static FORBIDEN_PARENT_CONTEXT_TO_DETECT_POTENTIAL_VAR_TYPE: List = ArrayList::new();