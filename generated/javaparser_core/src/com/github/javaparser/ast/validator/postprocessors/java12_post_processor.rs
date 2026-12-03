/// Processes the generic AST into a Java 12 AST and validates it.
pub struct Java12PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java11_post_processor::Java11PostProcessor,
}