use crate::com::github::javaparser::ast::stmt::TryStmt;
use crate::com::github::javaparser::ast::validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::Validator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::ModifierValidator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::UnderscoreKeywordValidator;

/// This validator validates according to Java 9 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk9/">https://openjdk.java.net/projects/jdk9/</a>
pub struct Java9Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java8_validator::Java8Validator,
	underscore_keyword_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
	modifiers: crate::com::github::javaparser::ast::validator::validator::Validator,
	try_with_resources: crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator,
}

impl Java9Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java9_validator::Java9Validator {
		Java8Validator::new();
		// Released Language Features
		/* 
	         * Note there is no validator that validates that "var" is not used in Java 9 and lower, since
	         * the parser will never create a VarType node (that is done by the Java 10 post-processor).
	         * You can add the node by hand, but that is obscure enough to ignore.
	         */ 
		self.add(self.underscore_keyword_validator);
		self.remove(self.base.base.base.base.base.base.base.base.base.no_modules)?;
		self.replace(self.base.modifiers_without_private_interface_methods, self.modifiers);
		self.replace(self.base.base.try_with_limited_resources, self.try_with_resources);
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java9Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java9Validator {}

impl java::util::function::BiConsumer for Java9Validator {}