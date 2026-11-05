use crate::com::github::javaparser::ast::validator::ReservedKeywordValidator;
use crate::com::github::javaparser::ast::validator::Validator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::ModifierValidator;

/// This validator validates according to Java 1.2 syntax rules.
pub struct Java1_2Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java1_1_validator::Java1_1Validator,
	modifiers_without_default_and_static_interface_methods_and_private_interface_methods: crate::com::github::javaparser::ast::validator::validator::Validator,
	strictfp_not_allowed: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java1_2Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java1_2_validator::Java1_2Validator {
		Java1_1Validator::new();
		self.replace(self.base.base.modifiers_without_strictfp_and_default_and_static_interface_methods_and_private_interface_methods, self.modifiers_without_default_and_static_interface_methods_and_private_interface_methods);
		self.add(self.strictfp_not_allowed);
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java1_2Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java1_2Validator {}

impl java::util::function::BiConsumer for Java1_2Validator {}