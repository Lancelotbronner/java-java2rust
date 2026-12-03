/// Processes the generic AST into a Java 16 AST and validates it.
pub struct Java16PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java15_post_processor::Java15PostProcessor,
}