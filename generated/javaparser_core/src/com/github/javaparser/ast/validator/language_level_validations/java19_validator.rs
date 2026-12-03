/// This validator validates according to Java 19 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/19/">https://openjdk.java.net/projects/jdk/19/</a>
pub struct Java19Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java18_validator::Java18Validator,
}

impl Java19Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java19_validator::Java19Validator {
		let mut self_ = Java19Validator {
			base: Java18Validator::new(),
		};
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java19Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java19Validator {}

impl java::util::function::BiConsumer for Java19Validator {}