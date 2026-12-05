use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Post-processor for Java 23 language features.
/// Java 23 does not introduce new syntax changes requiring post-processing.
pub struct Java23PostProcessor {
	base: Java22PostProcessor,
}