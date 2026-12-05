use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Post-processor for Java 24 language features.
/// Java 24 does not introduce new syntax changes requiring post-processing.
pub struct Java24PostProcessor {
	base: Java23PostProcessor,
}