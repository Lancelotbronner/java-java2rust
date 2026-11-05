/// This validator validates according to Java 12 syntax rules -- including incubator/preview/second preview features.
/// @see <a href="https://openjdk.java.net/projects/jdk/12/">https://openjdk.java.net/projects/jdk/12/</a>
pub struct Java12PreviewValidator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java12_validator::Java12Validator,
}

impl Java12PreviewValidator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java12_preview_validator::Java12PreviewValidator {
		let mut self_ = Java12PreviewValidator {
			base: Java12Validator::new(),
		};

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
			self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.no_switch_expressions)?;
			self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.only_one_label_in_switch_case)?;
		}
	// 2nd Preview
	// No new 2nd preview language features added within Java 12
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java12PreviewValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java12PreviewValidator {}

impl java::util::function::BiConsumer for Java12PreviewValidator {}