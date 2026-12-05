use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Processes the generic AST into a Java 22 AST and validates it.
pub struct Java22PostProcessor {
	base: Java21PostProcessor,
}