use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Processes the generic AST into a Java 20 AST and validates it.
pub struct Java20PostProcessor {
	base: Java19PostProcessor,
}