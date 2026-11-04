/// Processes the generic AST into a Java 18 AST and validates it.
pub struct Java18PostProcessor {
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}