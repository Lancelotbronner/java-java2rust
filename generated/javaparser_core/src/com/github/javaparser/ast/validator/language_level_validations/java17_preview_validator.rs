/// This validator validates according to Java 17 syntax rules -- including incubator/preview/second preview features.
/// @see <a href="https://openjdk.java.net/projects/jdk/17/">https://openjdk.java.net/projects/jdk/17/</a>
pub struct Java17PreviewValidator {
	var_only_on_local_variable_definition_and_for_and_try: crate::com::github::javaparser::ast::validator::validator::Validator,
	var_also_in_lambda_parameters: crate::com::github::javaparser::ast::validator::validator::Validator,
	record_as_type_identifier_not_allowed: crate::com::github::javaparser::ast::validator::validator::Validator,
	record_declaration_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
	switch_expr_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java17PreviewValidator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java17_preview_validator::Java17PreviewValidator {
		super();
	// Incubator
	// No new incubator language features added in Java 17
	// Preview
	// No new preview language features added in Java 17
	// 2nd Preview
	// No new 2nd preview language features added in Java 17
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java17PreviewValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java17PreviewValidator {}

impl java::util::function::BiConsumer for Java17PreviewValidator {}