/// Processes the generic AST into a Java 16 AST and validates it.
pub struct Java16PostProcessor {
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}