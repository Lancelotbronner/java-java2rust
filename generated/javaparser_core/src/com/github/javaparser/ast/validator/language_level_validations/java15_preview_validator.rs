/// This validator validates according to Java 15 syntax rules -- including incubator/preview/second preview features.
/// @see <a href="https://openjdk.java.net/projects/jdk/15/">https://openjdk.java.net/projects/jdk/15/</a>
pub struct Java15PreviewValidator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java15_validator::Java15Validator,
}

impl Java15PreviewValidator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java15_preview_validator::Java15PreviewValidator {
		let mut self_ = Java15PreviewValidator {
			base: Java15Validator::new(),
		};

		// Incubator
		// No new incubator language features added within Java 15
		// Preview
		// remove(noSealedClasses); // Sealed Classes - first preview within Java 15 - https://openjdk.java.net/jeps/360
		// 2nd Preview
		// Pattern Matching for instanceof - 2nd preview in Java 15 - https://openjdk.java.net/jeps/305
		self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_pattern_matching_instance_of)?;
		{
			// Records - 2nd preview within Java 15 - https://openjdk.java.net/jeps/384
			self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_record_declaration)?;
			self_.add(self_.base.base.record_as_type_identifier_not_allowed);
			self_.add(self_.base.base.record_declaration_validator);
		}
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java15PreviewValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java15PreviewValidator {}

impl java::util::function::BiConsumer for Java15PreviewValidator {}