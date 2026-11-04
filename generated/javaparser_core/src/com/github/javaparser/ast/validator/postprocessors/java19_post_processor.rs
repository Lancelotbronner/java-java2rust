/// Processes the generic AST into a Java 19 AST and validates it.
pub struct Java19PostProcessor {
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}