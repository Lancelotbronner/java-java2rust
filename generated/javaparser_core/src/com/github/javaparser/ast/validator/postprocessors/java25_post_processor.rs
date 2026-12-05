use crate::com::github::javaparser::ast::validator::postprocessors::*;

/// Post-processor for Java 25 language features.
pub struct Java25PostProcessor {
	base: Java24PostProcessor,
}