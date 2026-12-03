/// Validator for Java 24 language features.
/// Java 24 does not introduce new syntax changes that affect parsing,
/// so this validator simply extends Java 23.
pub struct Java24Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java23_validator::Java23Validator,
}

impl Java24Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java24_validator::Java24Validator {
		let mut self_ = Java24Validator {
			base: Java23Validator::new(),
		};
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java24Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java24Validator {}

impl java::util::function::BiConsumer for Java24Validator {}