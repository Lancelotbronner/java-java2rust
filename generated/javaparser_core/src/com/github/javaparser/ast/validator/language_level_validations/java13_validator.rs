/// This validator validates according to Java 13 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/13/">https://openjdk.java.net/projects/jdk/13/</a>
pub struct Java13Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java12_validator::Java12Validator,
}

impl Java13Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java13_validator::Java13Validator {
		Java12Validator::new();
	// Released Language Features
	// No new released language features added in Java 13
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java13Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java13Validator {}

impl java::util::function::BiConsumer for Java13Validator {}