/// Processes the generic AST into a Java 21 AST and validates it.
pub struct Java21PostProcessor {
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}