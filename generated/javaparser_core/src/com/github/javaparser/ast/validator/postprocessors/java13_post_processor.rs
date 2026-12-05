use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Processes the generic AST into a Java 13 AST and validates it.
pub struct Java13PostProcessor {
	base: Java12PostProcessor,
}