/// Post-processor for Java 23 language features.
/// Java 23 does not introduce new syntax changes requiring post-processing.
pub struct Java23PostProcessor {
	var_node_creator: crate::com::github::javaparser::processor::Processor,
}