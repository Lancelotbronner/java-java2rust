/// This validator validates according to Java 1.4 syntax rules.
pub struct Java1_4Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java1_3_validator::Java1_3Validator,
}

impl Java1_4Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java1_4_validator::Java1_4Validator {
		let mut self_ = Java1_4Validator {
			base: Java1_3Validator::new(),
		};

		self_.remove(self_.base.base.base.base.no_assert_keyword)?;
		self_.add(self_.base.base.base.base.no_assert_identifer);
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java1_4Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java1_4Validator {}

impl java::util::function::BiConsumer for Java1_4Validator {}