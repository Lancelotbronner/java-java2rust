/// Processes the generic AST into a Java 13 AST and validates it.
pub struct Java13PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java12_post_processor::Java12PostProcessor,
}