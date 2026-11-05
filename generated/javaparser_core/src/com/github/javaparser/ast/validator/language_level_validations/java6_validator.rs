/// This validator validates according to Java 6 syntax rules.
pub struct Java6Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java5_validator::Java5Validator,
}

impl Java6Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java6_validator::Java6Validator {
		let mut self_ = Java6Validator {
			base: Java5Validator::new(),
		};
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java6Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java6Validator {}

impl java::util::function::BiConsumer for Java6Validator {}