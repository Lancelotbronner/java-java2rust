/// Processes the generic AST into a Java 13 AST and validates it.
pub struct Java13PostProcessor {
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}