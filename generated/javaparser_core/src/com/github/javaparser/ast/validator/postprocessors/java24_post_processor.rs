/// Post-processor for Java 24 language features.
/// Java 24 does not introduce new syntax changes requiring post-processing.
pub struct Java24PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java23_post_processor::Java23PostProcessor,
}