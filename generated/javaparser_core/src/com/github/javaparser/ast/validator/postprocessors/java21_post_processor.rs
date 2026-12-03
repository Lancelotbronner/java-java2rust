/// Processes the generic AST into a Java 21 AST and validates it.
pub struct Java21PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java20_post_processor::Java20PostProcessor,
}