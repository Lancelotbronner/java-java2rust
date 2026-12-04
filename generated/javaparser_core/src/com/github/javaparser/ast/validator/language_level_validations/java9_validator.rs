use crate::com::github::javaparser::ast::stmt::try_stmt::TryStmt;
use crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::validator::Validator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::modifier_validator::ModifierValidator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::underscore_keyword_validator::UnderscoreKeywordValidator;

/// This validator validates according to Java 9 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk9/">https://openjdk.java.net/projects/jdk9/</a>
pub struct Java9Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java8_validator::Java8Validator,
	underscore_keyword_validator: crate::com::github::javaparser::ast::validator::validator::Validator = UnderscoreKeywordValidator::new(),
	modifiers: crate::com::github::javaparser::ast::validator::validator::Validator = ModifierValidator::new(true, true, true),
	try_with_resources: crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator = SingleNodeTypeValidator::new(java::lang::class_of::<TryStmt>(), |n, reporter| {
	if n.get_catch_clauses().is_empty() && n.get_resources().is_empty() && !n.get_finally_block().is_present() {
		reporter.report(n, "Try has no finally, no catch, and no resources.");
	}
}),
}

impl Java9Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java9_validator::Java9Validator {
		let mut self_ = Java9Validator {
			base: Java8Validator::new(),
			..
		};

		// Released Language Features
		/* 
	         * Note there is no validator that validates that "var" is not used in Java 9 and lower, since
	         * the parser will never create a VarType node (that is done by the Java 10 post-processor).
	         * You can add the node by hand, but that is obscure enough to ignore.
	         */ 
		self_.add(self_.underscore_keyword_validator);
		self_.remove(self_.base.base.base.base.base.base.base.base.base.no_modules)?;
		self_.replace(self_.base.modifiers_without_private_interface_methods, self_.modifiers);
		self_.replace(self_.base.base.try_with_limited_resources, self_.try_with_resources);
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java9Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java9Validator {}

impl java::util::function::BiConsumer for Java9Validator {}