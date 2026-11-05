use crate::com::github::javaparser::ast::body::RecordDeclaration;
use crate::com::github::javaparser::ast::expr::SwitchExpr;
use crate::com::github::javaparser::ast::validator::RecordAsTypeIdentifierNotAllowed;
use crate::com::github::javaparser::ast::validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::Validator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::RecordDeclarationValidator;
use crate::com::github::javaparser::ast::validator::language_level_validations::chunks::SwitchExprValidator;

/// This validator validates according to Java 14 syntax rules.
/// @see <a href="https://openjdk.java.net/projects/jdk/14/">https://openjdk.java.net/projects/jdk/14/</a>
pub struct Java14Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java13_validator::Java13Validator,
	record_as_type_identifier_not_allowed: crate::com::github::javaparser::ast::validator::validator::Validator,
	record_declaration_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
	switch_expr_validator: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java14Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java14_validator::Java14Validator {
		Java13Validator::new();
		// Released Language Features
		{
			/* 
	             * Switch Expressions (Standard) - released within Java 14 - https://openjdk.java.net/jeps/361
	             * <ul>
	             *     <li>Switch permissions are permitted</li>
	             *     <li>Previous preview allowed only a single label - this permits multiple.</li>
	             *     <li>Yield is now permitted within a switch expression.</li>
	             * </ul>
	             */ 
			self.remove(self.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_switch_expressions)?;
			self.remove(self.base.base.base.base.base.base.base.base.base.base.base.base.base.base.only_one_label_in_switch_case)?;
			self.remove(self.base.base.base.base.base.base.base.base.base.base.base.base.base.base.no_yield)?;
			self.add(self.switch_expr_validator);
		}
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java14Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java14Validator {}

impl java::util::function::BiConsumer for Java14Validator {}