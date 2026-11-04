/// Processes the generic AST into a Java 11 AST and validates it.
pub struct Java11PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java10_post_processor::Java10PostProcessor,
}