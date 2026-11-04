/// This validator validates according to Java 16 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/16/">https://openjdk.java.net/projects/jdk/16/</a>
pub struct Java16Validator {
	var_only_on_local_variable_definition_and_for_and_try: crate::com::github::javaparser::ast::validator::validator::Validator,
	var_also_in_lambda_parameters: crate::com::github::javaparser::ast::validator::validator::Validator,
	record_as_type_identifier_not_allowed: crate::com::github::javaparser::ast::validator::validator::Validator,
	record_declaration_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
	switch_expr_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java16Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java16_validator::Java16Validator {
		super();
		// Released Language Features
		// Pattern Matching for instanceof released within Java 16 - https://openjdk.java.net/jeps/305
		self.remove(no_pattern_matching_instance_of)?;
		{
			// Records released within Java 16 - https://openjdk.java.net/jeps/395
			self.remove(no_record_declaration)?;
			// local interface released within Java 16 -
			// https://docs.oracle.com/javase/specs/jls/se16/html/jls-14.html#jls-14.3
			self.remove(inner_classes)?;
			self.add(record_as_type_identifier_not_allowed);
			self.add(record_declaration_validator);
		}
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java16Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java16Validator {}

impl java::util::function::BiConsumer for Java16Validator {}