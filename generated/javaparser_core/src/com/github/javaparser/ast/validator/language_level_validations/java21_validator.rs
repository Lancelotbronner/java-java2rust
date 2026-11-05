/// This validator validates according to Java 21 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/21/">https://openjdk.java.net/projects/jdk/21/</a>
pub struct Java21Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java20_validator::Java20Validator,
}

impl Java21Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java21_validator::Java21Validator {
		Java20Validator::new();
		self.remove(self.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_switch_null_default)?;
		self.remove(self.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_switch_patterns)?;
		self.remove(self.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_record_patterns)?;
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java21Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java21Validator {}

impl java::util::function::BiConsumer for Java21Validator {}