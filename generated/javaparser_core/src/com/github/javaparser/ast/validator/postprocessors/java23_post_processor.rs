/// Post-processor for Java 23 language features.
/// Java 23 does not introduce new syntax changes requiring post-processing.
pub struct Java23PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java22_post_processor::Java22PostProcessor,
}