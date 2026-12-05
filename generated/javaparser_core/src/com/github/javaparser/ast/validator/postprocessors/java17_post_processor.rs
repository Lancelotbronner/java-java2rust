use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Processes the generic AST into a Java 17 AST and validates it.
pub struct Java17PostProcessor {
	base: Java16PostProcessor,
}