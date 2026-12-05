use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Processes the generic AST into a Java 11 AST and validates it.
pub struct Java11PostProcessor {
	base: Java10PostProcessor,
}