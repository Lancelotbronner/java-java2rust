/// This validator validates according to Java 18 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/18/">https://openjdk.java.net/projects/jdk/18/</a>
pub struct Java18Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java17_validator::Java17Validator,
}

impl Java18Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java18_validator::Java18Validator {
		let mut self_ = Java18Validator {
			base: Java17Validator::new(),
		};
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java18Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java18Validator {}

impl java::util::function::BiConsumer for Java18Validator {}