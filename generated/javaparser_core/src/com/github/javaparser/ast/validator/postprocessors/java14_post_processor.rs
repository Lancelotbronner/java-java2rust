/// Processes the generic AST into a Java 14 AST and validates it.
pub struct Java14PostProcessor {
	base: crate::com::github::javaparser::ast::validator::postprocessors::java13_post_processor::Java13PostProcessor,
}