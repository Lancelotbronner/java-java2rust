/// This validator validates according to Java 13 syntax rules -- including incubator/preview/second preview features.
/// @see <a href="https://openjdk.java.net/projects/jdk/13/">https://openjdk.java.net/projects/jdk/13/</a>
pub struct Java13PreviewValidator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java13_validator::Java13Validator,
}

impl Java13PreviewValidator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java13_preview_validator::Java13PreviewValidator {
		let mut self_ = Java13PreviewValidator {
			base: Java13Validator::new(),
		};

		// Incubator
		// No new incubator language features added within Java 13
		// Preview
		// Text Block Literals - first preview within Java 13 - https://openjdk.java.net/jeps/355
		self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_text_block_literal)?;
		// 2nd Preview
		{
			/* 
	             * Switch Expressions (2nd Preview) - 2nd Preview within Java 13 - https://openjdk.java.net/jeps/354
	             * <ul>
	             *     <li>Switch permissions are added within this preview.</li>
	             *     <li>Multiple labels is NOT YET PERMITTED -- introduced within Java 14 release.</li>
	             *     <li>Yield keyword -- introduced within Java 13 preview.</li>
	             * </ul>
	             */ 
			self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_switch_expressions)?;
			self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.only_one_label_in_switch_case)?;
			self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_yield)?;
		}
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java13PreviewValidator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java13PreviewValidator {}

impl java::util::function::BiConsumer for Java13PreviewValidator {}