/// This validator validates according to Java 16 syntax rules -- including incubator/preview/second preview features.
/// @see <a href="https://openjdk.java.net/projects/jdk/16/">https://openjdk.java.net/projects/jdk/16/</a>
pub struct Java16PreviewValidator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java16_validator::Java16Validator,
}

impl Java16PreviewValidator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java16_preview_validator::Java16PreviewValidator {
		let mut self_ = Java16PreviewValidator {
			base: Java16Validator::new(),
		};
	// Incubator
	// No new incubator language features added in Java 16
	// Preview
	// No new preview language features added in Java 16
	// 2nd Preview
	// TODO: remove(noSealedClasses); // Sealed Classes - 2nd preview in Java 16 - https://openjdk.java.net/jeps/397
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java16PreviewValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java16PreviewValidator {}

impl java::util::function::BiConsumer for Java16PreviewValidator {}