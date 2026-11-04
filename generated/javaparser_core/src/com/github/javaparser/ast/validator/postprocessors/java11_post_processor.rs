/// Processes the generic AST into a Java 11 AST and validates it.
pub struct Java11PostProcessor {
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}