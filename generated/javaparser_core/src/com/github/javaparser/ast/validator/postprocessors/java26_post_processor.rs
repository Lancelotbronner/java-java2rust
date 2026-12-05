use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Post-processor for Java 26 language features.
pub struct Java26PostProcessor {
	base: Java25PostProcessor,
}