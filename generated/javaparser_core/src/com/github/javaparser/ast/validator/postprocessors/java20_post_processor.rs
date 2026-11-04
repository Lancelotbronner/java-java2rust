/// Processes the generic AST into a Java 20 AST and validates it.
pub struct Java20PostProcessor {
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}