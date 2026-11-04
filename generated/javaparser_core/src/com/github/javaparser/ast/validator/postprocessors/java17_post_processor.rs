/// Processes the generic AST into a Java 17 AST and validates it.
pub struct Java17PostProcessor {
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}