/// This validator validates according to Java 15 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/15/">https://openjdk.java.net/projects/jdk/15/</a>
pub struct Java15Validator {
	var_only_on_local_variable_definition_and_for_and_try: com::github::javaparser::ast::validator::validator::Validator,
	var_also_in_lambda_parameters: com::github::javaparser::ast::validator::validator::Validator,
	record_as_type_identifier_not_allowed: com::github::javaparser::ast::validator::validator::Validator,
	record_declaration_validator: com::github::javaparser::ast::validator::validator::Validator,
	switch_expr_validator: com::github::javaparser::ast::validator::validator::Validator,
}

impl Java15Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> com::github::javaparser::ast::validator::language_level_validations::java15_validator::Java15Validator {
		super();
		// Released Language Features
		// Text Block Literals - released within Java 15 - https://openjdk.java.net/jeps/378
		self.remove(no_text_block_literal)?;
	}
}

impl com::github::javaparser::ast::validator::validator::Validator for Java15Validator {}

impl com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java15Validator {}

impl /* Java */ java::util::function::BiConsumer /**/ for Java15Validator {}