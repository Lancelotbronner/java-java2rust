use crate::com::github::javaparser::ParserConfiguration;
use crate::com::github::javaparser::ast::body::ClassOrInterfaceDeclaration;
use crate::com::github::javaparser::ast::validator::SimpleValidator;
use crate::com::github::javaparser::ast::validator::Validator;

/// This validator validates according to Java 17 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/17/">https://openjdk.java.net/projects/jdk/17/</a>
pub struct Java17Validator {
	var_only_on_local_variable_definition_and_for_and_try: crate::com::github::javaparser::ast::validator::validator::Validator,
	var_also_in_lambda_parameters: crate::com::github::javaparser::ast::validator::validator::Validator,
	record_as_type_identifier_not_allowed: crate::com::github::javaparser::ast::validator::validator::Validator,
	record_declaration_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
	switch_expr_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
	sealed_not_allowed_as_identifier: crate::com::github::javaparser::ast::validator::validator::Validator,
	permits_not_allowed_as_identifier: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java17Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java17_validator::Java17Validator {
		super();
		// Released Language Features
		// Sealed Classes - https://openjdk.java.net/jeps/409
		self.add(self.sealed_not_allowed_as_identifier);
		self.add(self.permits_not_allowed_as_identifier);
		self.remove(no_sealed_classes)?;
		self.remove(no_permits_list_in_classes)?;
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java17Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java17Validator {}

impl java::util::function::BiConsumer for Java17Validator {}