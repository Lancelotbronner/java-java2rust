/// This validator validates according to Java 14 syntax rules -- including incubator/preview/second preview features.
/// @see <a href="https://openjdk.java.net/projects/jdk/14/">https://openjdk.java.net/projects/jdk/14/</a>
pub struct Java14PreviewValidator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java14_validator::Java14Validator,
}

impl Java14PreviewValidator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java14_preview_validator::Java14PreviewValidator {
		let mut self_ = Java14PreviewValidator {
			base: Java14Validator::new(),
		};

		// Incubator
		// No new incubator language features added within Java 14
		// Preview
		// Pattern Matching for instanceof - first preview within Java 14 - https://openjdk.java.net/jeps/305
		self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_pattern_matching_instance_of)?;
		{
			// first preview within Java 14 - https://openjdk.java.net/jeps/359
			self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_record_declaration)?;
			self_.add(self_.base.record_as_type_identifier_not_allowed);
			self_.add(self_.base.record_declaration_validator);
		}
		// 2nd Preview
		// Text Block Literals - 2nd preview within Java 14 - https://openjdk.java.net/jeps/378
		self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_text_block_literal)?;
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java14PreviewValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java14PreviewValidator {}

impl java::util::function::BiConsumer for Java14PreviewValidator {}