/// Processes the generic AST into a Java 22 AST and validates it.
pub struct Java22PostProcessor {
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}