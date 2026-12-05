use crate::com::github::javaparser::ast::validator::language_level_validations::*;
use crate::com::github::javaparser::ast::validator::reserved_keyword_validator::ReservedKeywordValidator;
use crate::com::github::javaparser::ast::validator::validator::Validator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::modifier_validator::ModifierValidator;

/// This validator validates according to Java 1.2 syntax rules.
pub struct Java1_2Validator {
	base: Java1_1Validator,
	modifiers_without_default_and_static_interface_methods_and_private_interface_methods: Validator = ModifierValidator::new(true, false, false),
	strictfp_not_allowed: Validator = ReservedKeywordValidator::new("strictfp"),
}

impl Java1_2Validator {
	pub fn new() -> Java1_2Validator {
		let mut self_ = Java1_2Validator {
			base: Java1_1Validator::new(),
			..
		};

		self_.replace(self_.base.base.modifiers_without_strictfp_and_default_and_static_interface_methods_and_private_interface_methods, self_.modifiers_without_default_and_static_interface_methods_and_private_interface_methods);
		self_.add(self_.strictfp_not_allowed);
		self_
	}
}

impl Validator for Java1_2Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java1_2Validator {}

impl java::util::function::BiConsumer for Java1_2Validator {}