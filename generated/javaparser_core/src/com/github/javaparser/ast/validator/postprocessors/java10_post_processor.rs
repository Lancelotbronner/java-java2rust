use crate::com::github::javaparser::ParseResult;
use crate::com::github::javaparser::ParserConfiguration;
use crate::com::github::javaparser::Processor;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::expr::ClassExpr;
use crate::com::github::javaparser::ast::type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::type::VarType;
use java::util::ArrayList;
use java::util::Arrays;
use java::util::List;

/// Processes the generic AST into a Java 10 AST and validates it.
pub struct Java10PostProcessor {
	var_node_creator: com::github::javaparser::processor::Processor,
}

impl Java10PostProcessor {
	static FORBIDEN_PARENT_CONTEXT_TO_DETECT_POTENTIAL_VAR_TYPE: Vec</* Java */ java::lang::Class /**/> = ArrayList::new();

	init {
	    FORBIDEN_PARENT_CONTEXT_TO_DETECT_POTENTIAL_VAR_TYPE.addAll(Arrays.asList(ClassExpr.class));
	}

	pub fn new() -> com::github::javaparser::ast::validator::postprocessors::java10_post_processor::Java10PostProcessor {
		self.add(self.var_node_creator);
	}
}