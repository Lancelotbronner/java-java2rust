/// Processes the generic AST into a Java 14 AST and validates it.
pub struct Java14PostProcessor {
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}