use crate::com::github::javaparser::parser_configuration::ParserConfiguration;
use crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use crate::com::github::javaparser::ast::stmt::local_class_declaration_stmt::LocalClassDeclarationStmt;
use crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::validator::Validator;

/// This validator validates according to Java 1.1 syntax rules.
pub struct Java1_1Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java1_0_validator::Java1_0Validator,
	inner_classes: crate::com::github::javaparser::ast::validator::validator::Validator = SingleNodeTypeValidator::new(java::lang::class_of::<ClassOrInterfaceDeclaration>(), |n, reporter| n.get_parent_node().if_present(|p| {
	if java::lang::instance_of::<LocalClassDeclarationStmt>(p) && n.is_interface() {
		reporter.report(n, UpgradeJavaMessage::new("There is no such thing as a local interface.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java16));
	}
})),
}

impl Java1_1Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java1_1_validator::Java1_1Validator {
		let mut self_ = Java1_1Validator {
			base: Java1_0Validator::new(),
			..
		};

		self_.replace(self_.base.no_inner_classes, self_.inner_classes);
		self_.remove(self_.base.no_reflection)?;
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java1_1Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java1_1Validator {}

impl java::util::function::BiConsumer for Java1_1Validator {}