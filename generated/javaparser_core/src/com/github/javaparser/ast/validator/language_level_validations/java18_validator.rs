/// This validator validates according to Java 18 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/18/">https://openjdk.java.net/projects/jdk/18/</a>
pub struct Java18Validator {
	var_only_on_local_variable_definition_and_for_and_try: com::github::javaparser::ast::validator::validator::Validator,
	var_also_in_lambda_parameters: com::github::javaparser::ast::validator::validator::Validator,
	record_as_type_identifier_not_allowed: com::github::javaparser::ast::validator::validator::Validator,
	record_declaration_validator: com::github::javaparser::ast::validator::validator::Validator,
	switch_expr_validator: com::github::javaparser::ast::validator::validator::Validator,
	sealed_not_allowed_as_identifier: com::github::javaparser::ast::validator::validator::Validator,
	permits_not_allowed_as_identifier: com::github::javaparser::ast::validator::validator::Validator,
}

impl Java18Validator {
	pub fn new() -> com::github::javaparser::ast::validator::language_level_validations::java18_validator::Java18Validator {
		super();
	}
}

impl com::github::javaparser::ast::validator::validator::Validator for Java18Validator {}

impl com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java18Validator {}

impl /* Java */ java::util::function::BiConsumer /**/ for Java18Validator {}