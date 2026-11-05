use crate::com::github::javaparser::ParserConfiguration;
use crate::com::github::javaparser::ast::Node;
use crate::com::github::javaparser::ast::NodeList;
use crate::com::github::javaparser::ast::expr::VariableDeclarationExpr;
use crate::com::github::javaparser::ast::node_types::NodeWithTypeArguments;
use crate::com::github::javaparser::ast::stmt::ForEachStmt;
use crate::com::github::javaparser::ast::r#type::PrimitiveType;
use crate::com::github::javaparser::ast::r#type::Type;
use crate::com::github::javaparser::ast::validator::ReservedKeywordValidator;
use crate::com::github::javaparser::ast::validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::TreeVisitorValidator;
use crate::com::github::javaparser::ast::validator::Validator;
use java::util::Optional;

/// This validator validates according to Java 5 syntax rules.
pub struct Java5Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java1_4_validator::Java1_4Validator,
	generics_without_diamond_operator: crate::com::github::javaparser::ast::validator::validator::Validator,
	no_primitive_generic_arguments: crate::com::github::javaparser::ast::validator::validator::Validator,
	for_each_stmt: crate::com::github::javaparser::ast::validator::validator::Validator,
	enum_not_allowed: crate::com::github::javaparser::ast::validator::validator::Validator,
}

impl Java5Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java5_validator::Java5Validator {
		Java1_4Validator::new();
		self.replace(self.base.base.base.base.base.no_generics, self.generics_without_diamond_operator);
		self.add(self.no_primitive_generic_arguments);
		self.add(self.enum_not_allowed);
		self.add(self.for_each_stmt);
		// TODO validate annotations on classes, fields and methods but nowhere else
		// The following is probably too simple.
		self.remove(self.base.base.base.base.base.no_annotations)?;
		self.remove(self.base.base.base.base.base.no_enums)?;
		self.remove(self.base.base.base.base.base.no_varargs)?;
		self.remove(self.base.base.base.base.base.no_for_each)?;
		self.remove(self.base.base.base.base.base.no_static_imports)?;
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java5Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java5Validator {}

impl java::util::function::BiConsumer for Java5Validator {}