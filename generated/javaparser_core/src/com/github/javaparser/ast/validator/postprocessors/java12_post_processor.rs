/// Processes the generic AST into a Java 12 AST and validates it.
pub struct Java12PostProcessor {
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}