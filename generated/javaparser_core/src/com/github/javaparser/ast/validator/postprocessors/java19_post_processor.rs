/// Processes the generic AST into a Java 19 AST and validates it.
pub struct Java19PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java18_post_processor::Java18PostProcessor,
}