/// Processes the generic AST into a Java 17 AST and validates it.
pub struct Java17PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java16_post_processor::Java16PostProcessor,
}