use crate::com::github::javaparser::ParserConfiguration;
use crate::com::github::javaparser::ast::body::ClassOrInterfaceDeclaration;
use crate::com::github::javaparser::ast::stmt::LocalClassDeclarationStmt;
use crate::com::github::javaparser::ast::validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::Validator;

/// This validator validates according to Java 1.1 syntax rules.
pub struct Java1_1Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java1_0_validator::Java1_0Validator,
	inner_classes: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java1_1Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java1_1_validator::Java1_1Validator {
		Java1_0Validator::new();
		self.replace(self.base.no_inner_classes, self.inner_classes);
		self.remove(self.base.no_reflection)?;
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java1_1Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java1_1Validator {}

impl java::util::function::BiConsumer for Java1_1Validator {}