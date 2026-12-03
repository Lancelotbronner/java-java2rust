/// This validator validates according to Java 10 syntax rules -- including incubator/preview/second preview features.
/// @see <a href="https://openjdk.java.net/projects/jdk/10/">https://openjdk.java.net/projects/jdk/10/</a>
pub struct Java10PreviewValidator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java10_validator::Java10Validator,
}

impl Java10PreviewValidator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java10_preview_validator::Java10PreviewValidator {
		let mut self_ = Java10PreviewValidator {
			base: Java10Validator::new(),
		};
	// Incubator
	// No incubator language features added within Java 10
	// Preview
	// No preview language features added within Java 10
	// 2nd Preview
	// No 2nd preview language features added within Java 10
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java10PreviewValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java10PreviewValidator {}

impl java::util::function::BiConsumer for Java10PreviewValidator {}