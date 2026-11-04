/// This validator validates according to Java 13 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/13/">https://openjdk.java.net/projects/jdk/13/</a>
pub struct Java13Validator {
	var_only_on_local_variable_definition_and_for_and_try: crate::com::github::javaparser::ast::validator::validator::Validator,
	var_also_in_lambda_parameters: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java13Validator {
	pub fn new() -> crate::com::github::javaparser::ast::validator::language_level_validations::java13_validator::Java13Validator {
		super();
	// Released Language Features
	// No new released language features added in Java 13
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java13Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java13Validator {}

impl java::util::function::BiConsumer for Java13Validator {}