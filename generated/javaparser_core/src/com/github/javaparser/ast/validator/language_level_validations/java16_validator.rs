/// This validator validates according to Java 16 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/16/">https://openjdk.java.net/projects/jdk/16/</a>
pub struct Java16Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java15_validator::Java15Validator,
}

impl Java16Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java16_validator::Java16Validator {
		let mut self_ = Java16Validator {
			base: Java15Validator::new(),
		};

		// Released Language Features
		// Pattern Matching for instanceof released within Java 16 - https://openjdk.java.net/jeps/305
		self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_pattern_matching_instance_of)?;
		{
			// Records released within Java 16 - https://openjdk.java.net/jeps/395
			self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_record_declaration)?;
			// local interface released within Java 16 -
			// https://docs.oracle.com/javase/specs/jls/se16/html/jls-14.html#jls-14.3
			self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.inner_classes)?;
			self_.add(self_.base.base.record_as_type_identifier_not_allowed);
			self_.add(self_.base.base.record_declaration_validator);
		}
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java16Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java16Validator {}

impl java::util::function::BiConsumer for Java16Validator {}