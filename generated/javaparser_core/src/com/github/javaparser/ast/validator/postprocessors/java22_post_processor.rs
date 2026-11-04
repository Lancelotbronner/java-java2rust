/// Processes the generic AST into a Java 22 AST and validates it.
pub struct Java22PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java21_post_processor::Java21PostProcessor,
}