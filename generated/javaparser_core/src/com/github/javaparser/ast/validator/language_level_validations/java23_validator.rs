/// Validator for Java 23 language features.
/// Java 23 does not introduce new syntax changes that affect parsing,
/// so this validator simply extends Java 22.
pub struct Java23Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java22_validator::Java22Validator,
}

impl Java23Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java23_validator::Java23Validator {
		let mut self_ = Java23Validator {
			base: Java22Validator::new(),
		};
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java23Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java23Validator {}

impl java::util::function::BiConsumer for Java23Validator {}