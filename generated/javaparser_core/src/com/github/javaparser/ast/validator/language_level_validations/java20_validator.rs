use crate::com::github::javaparser::ast::validator::language_level_validations::*;

/// This validator validates according to Java 20 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/20/">https://openjdk.java.net/projects/jdk/20/</a>
pub struct Java20Validator {
	base: Java19Validator,
}

impl Java20Validator {
	pub fn new() -> Java20Validator {
		Java20Validator {
			base: Java19Validator::new(),
		}
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java20Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java20Validator {}

impl java::util::function::BiConsumer for Java20Validator {}