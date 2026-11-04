/// This validator validates according to Java 16 syntax rules -- including incubator/preview/second preview features.
/// @see <a href="https://openjdk.java.net/projects/jdk/16/">https://openjdk.java.net/projects/jdk/16/</a>
pub struct Java16PreviewValidator {
	var_only_on_local_variable_definition_and_for_and_try: crate::com::github::javaparser::ast::validator::validator::Validator,
	var_also_in_lambda_parameters: crate::com::github::javaparser::ast::validator::validator::Validator,
	record_as_type_identifier_not_allowed: crate::com::github::javaparser::ast::validator::validator::Validator,
	record_declaration_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
	switch_expr_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java16PreviewValidator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java16_preview_validator::Java16PreviewValidator {
		super();
	// Incubator
	// No new incubator language features added in Java 16
	// Preview
	// No new preview language features added in Java 16
	// 2nd Preview
	// TODO: remove(noSealedClasses); // Sealed Classes - 2nd preview in Java 16 - https://openjdk.java.net/jeps/397
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java16PreviewValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java16PreviewValidator {}

impl java::util::function::BiConsumer for Java16PreviewValidator {}