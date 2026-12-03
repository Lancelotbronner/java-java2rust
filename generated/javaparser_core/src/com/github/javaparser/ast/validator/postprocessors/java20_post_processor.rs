/// Processes the generic AST into a Java 20 AST and validates it.
pub struct Java20PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java19_post_processor::Java19PostProcessor,
}