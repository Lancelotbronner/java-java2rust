use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Processes the generic AST into a Java 12 AST and validates it.
pub struct Java12PostProcessor {
	base: Java11PostProcessor,
}