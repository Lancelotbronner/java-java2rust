/// This validator validates according to Java 15 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/15/">https://openjdk.java.net/projects/jdk/15/</a>
pub struct Java15Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java14_validator::Java14Validator,
}

impl Java15Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java15_validator::Java15Validator {
		let mut self_ = Java15Validator {
			base: Java14Validator::new(),
		};

		// Released Language Features
		// Text Block Literals - released within Java 15 - https://openjdk.java.net/jeps/378
		self_.remove(self_.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_text_block_literal)?;
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java15Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java15Validator {}

impl java::util::function::BiConsumer for Java15Validator {}