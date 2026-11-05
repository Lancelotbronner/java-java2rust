/// This validator validates according to Java 1.3 syntax rules.
pub struct Java1_3Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java1_2_validator::Java1_2Validator,
}

impl Java1_3Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java1_3_validator::Java1_3Validator {
		let mut self_ = Java1_3Validator {
			base: Java1_2Validator::new(),
		};
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java1_3Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java1_3Validator {}

impl java::util::function::BiConsumer for Java1_3Validator {}