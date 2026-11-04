/// This validator validates according to Java 12 syntax rules -- including incubator/preview/second preview features.
/// @see <a href="https://openjdk.java.net/projects/jdk/12/">https://openjdk.java.net/projects/jdk/12/</a>
pub struct Java12PreviewValidator {
	var_only_on_local_variable_definition_and_for_and_try: crate::com::github::javaparser::ast::validator::validator::Validator,
	var_also_in_lambda_parameters: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java12PreviewValidator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java12_preview_validator::Java12PreviewValidator {
		super();
		// Incubator
		// No new incubator language features added within Java 12
		// Preview
		{
			/* 
	             * Switch Expressions (Preview) - first preview within Java 12 - https://openjdk.java.net/jeps/325
	             * <ul>
	             *     <li>Switch permissions are added within this preview.</li>
	             *     <li>Multiple labels is NOT YET PERMITTED -- introduced within Java 14 release.</li>
	             *     <li>Yield keyword is NOT YET PERMITTED -- introduced within Java 13 preview.</li>
	             * </ul>
	             */ 
			self.remove(no_switch_expressions)?;
			self.remove(only_one_label_in_switch_case)?;
		}
	// 2nd Preview
	// No new 2nd preview language features added within Java 12
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java12PreviewValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java12PreviewValidator {}

impl java::util::function::BiConsumer for Java12PreviewValidator {}