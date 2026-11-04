/// Processes the generic AST into a Java 15 AST and validates it.
pub struct Java15PostProcessor {
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}