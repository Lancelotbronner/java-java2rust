/// This validator validates according to Java 21 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/21/">https://openjdk.java.net/projects/jdk/21/</a>
pub struct Java21Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java20_validator::Java20Validator,
}

impl Java21Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java21_validator::Java21Validator {
		let mut self_ = Java21Validator {
			base: Java20Validator::new(),
		};

		self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_switch_null_default)?;
		self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_switch_patterns)?;
		self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_record_patterns)?;
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java21Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java21Validator {}

impl java::util::function::BiConsumer for Java21Validator {}