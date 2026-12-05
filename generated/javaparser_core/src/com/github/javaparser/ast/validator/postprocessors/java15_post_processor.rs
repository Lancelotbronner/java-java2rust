use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Processes the generic AST into a Java 15 AST and validates it.
pub struct Java15PostProcessor {
	base: Java14PostProcessor,
}