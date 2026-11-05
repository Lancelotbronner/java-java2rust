/// This validator validates according to Java 11 syntax rules -- including incubator/preview/second preview features.
/// @see <a href="https://openjdk.java.net/projects/jdk/11/">https://openjdk.java.net/projects/jdk/11/</a>
pub struct Java11PreviewValidator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java11_validator::Java11Validator,
}

impl Java11PreviewValidator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java11_preview_validator::Java11PreviewValidator {
		let mut self_ = Java11PreviewValidator {
			base: Java11Validator::new(),
		};
	// Incubator
	// No incubator language features added within Java 11
	// Preview
	// No preview language features added within Java 11
	// 2nd Preview
	// No 2nd preview language features added within Java 11
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java11PreviewValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java11PreviewValidator {}

impl java::util::function::BiConsumer for Java11PreviewValidator {}