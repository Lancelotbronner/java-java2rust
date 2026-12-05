use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Processes the generic AST into a Java 16 AST and validates it.
pub struct Java16PostProcessor {
	base: Java15PostProcessor,
}