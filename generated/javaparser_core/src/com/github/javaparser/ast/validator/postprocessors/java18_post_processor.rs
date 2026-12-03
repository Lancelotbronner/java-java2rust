/// Processes the generic AST into a Java 18 AST and validates it.
pub struct Java18PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java17_post_processor::Java17PostProcessor,
}