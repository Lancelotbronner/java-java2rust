use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Processes the generic AST into a Java 18 AST and validates it.
pub struct Java18PostProcessor {
	base: Java17PostProcessor,
}