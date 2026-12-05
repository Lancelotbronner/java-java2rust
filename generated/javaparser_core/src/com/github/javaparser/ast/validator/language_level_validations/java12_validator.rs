use crate::com::github::javaparser::ast::validator::language_level_validations::*;

/// This validator validates according to Java 12 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/12/">https://openjdk.java.net/projects/jdk/12/</a>
pub struct Java12Validator {
	base: Java11Validator,
}

impl Java12Validator {
	pub fn new() -> Java12Validator {
	// Released Language Features
	// No new released language features added within Java 12
		Java12Validator {
			base: Java11Validator::new(),
		}
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java12Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java12Validator {}

impl java::util::function::BiConsumer for Java12Validator {}