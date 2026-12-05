use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Processes the generic AST into a Java 14 AST and validates it.
pub struct Java14PostProcessor {
	base: Java13PostProcessor,
}