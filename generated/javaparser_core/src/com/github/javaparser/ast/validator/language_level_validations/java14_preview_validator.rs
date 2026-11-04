/// This validator validates according to Java 14 syntax rules -- including incubator/preview/second preview features.
/// @see <a href="https://openjdk.java.net/projects/jdk/14/">https://openjdk.java.net/projects/jdk/14/</a>
pub struct Java14PreviewValidator {
	var_only_on_local_variable_definition_and_for_and_try: crate::com::github::javaparser::ast::validator::validator::Validator,
	var_also_in_lambda_parameters: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java14PreviewValidator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java14_preview_validator::Java14PreviewValidator {
		super();
		// Incubator
		// No new incubator language features added within Java 14
		// Preview
		// Pattern Matching for instanceof - first preview within Java 14 - https://openjdk.java.net/jeps/305
		self.remove(no_pattern_matching_instance_of)?;
		{
			// first preview within Java 14 - https://openjdk.java.net/jeps/359
			self.remove(no_record_declaration)?;
			self.add(record_as_type_identifier_not_allowed);
			self.add(record_declaration_validator);
		}
		// 2nd Preview
		// Text Block Literals - 2nd preview within Java 14 - https://openjdk.java.net/jeps/378
		self.remove(no_text_block_literal)?;
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java14PreviewValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java14PreviewValidator {}

impl java::util::function::BiConsumer for Java14PreviewValidator {}