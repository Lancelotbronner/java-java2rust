/// Validator for Java 25 language features:
/// - Module imports {@see https://openjdk.org/jeps/511}
/// - Compact class declarations (WIP) {@see https://openjdk.org/jeps/512}
/// - Flexible constructor bodies (WIP) {@see https://openjdk.org/jeps/513}
pub struct Java25Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java24_validator::Java24Validator,
}

impl Java25Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java25_validator::Java25Validator {
		Java24Validator::new();
		self.remove(self.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_module_imports)?;
		self.remove(self.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.explicit_constructor_invocation_must_be_first_statement)?;
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java25Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java25Validator {}

impl java::util::function::BiConsumer for Java25Validator {}