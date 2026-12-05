use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Processes the generic AST into a Java 19 AST and validates it.
pub struct Java19PostProcessor {
	base: Java18PostProcessor,
}