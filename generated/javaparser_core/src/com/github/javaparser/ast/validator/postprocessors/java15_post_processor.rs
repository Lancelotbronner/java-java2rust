/// Processes the generic AST into a Java 15 AST and validates it.
pub struct Java15PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java14_post_processor::Java14PostProcessor,
}