/// Validator for Java 26 language features.
/// Java 26 does not introduce new syntax changes that affect parsing,
/// so this validator simply extends Java 25.
pub struct Java26Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java25_validator::Java25Validator,
}

impl Java26Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java26_validator::Java26Validator {
		let mut self_ = Java26Validator {
			base: Java25Validator::new(),
		};
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java26Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java26Validator {}

impl java::util::function::BiConsumer for Java26Validator {}