/// This validator validates according to Java 15 syntax rules -- including incubator/preview/second preview features.
/// @see <a href="https://openjdk.java.net/projects/jdk/15/">https://openjdk.java.net/projects/jdk/15/</a>
pub struct Java15PreviewValidator {
	var_only_on_local_variable_definition_and_for_and_try: crate::com::github::javaparser::ast::validator::validator::Validator,
	var_also_in_lambda_parameters: crate::com::github::javaparser::ast::validator::validator::Validator,
	record_as_type_identifier_not_allowed: crate::com::github::javaparser::ast::validator::validator::Validator,
	record_declaration_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
	switch_expr_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java15PreviewValidator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java15_preview_validator::Java15PreviewValidator {
		super();
		// Incubator
		// No new incubator language features added within Java 15
		// Preview
		// remove(noSealedClasses); // Sealed Classes - first preview within Java 15 - https://openjdk.java.net/jeps/360
		// 2nd Preview
		// Pattern Matching for instanceof - 2nd preview in Java 15 - https://openjdk.java.net/jeps/305
		self.remove(no_pattern_matching_instance_of)?;
		{
			// Records - 2nd preview within Java 15 - https://openjdk.java.net/jeps/384
			self.remove(no_record_declaration)?;
			self.add(record_as_type_identifier_not_allowed);
			self.add(record_declaration_validator);
		}
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java15PreviewValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java15PreviewValidator {}

impl java::util::function::BiConsumer for Java15PreviewValidator {}