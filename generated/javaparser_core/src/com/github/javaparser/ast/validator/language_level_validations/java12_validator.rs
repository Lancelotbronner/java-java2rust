/// This validator validates according to Java 12 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/12/">https://openjdk.java.net/projects/jdk/12/</a>
pub struct Java12Validator {
	var_only_on_local_variable_definition_and_for_and_try: crate::com::github::javaparser::ast::validator::validator::Validator,
	var_also_in_lambda_parameters: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java12Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java12_validator::Java12Validator {
		super();
	// Released Language Features
	// No new released language features added within Java 12
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java12Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java12Validator {}

impl java::util::function::BiConsumer for Java12Validator {}