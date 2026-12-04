use crate::com::github::javaparser::parser_configuration::ParserConfiguration;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr;
use crate::com::github::javaparser::ast::node_types::node_with_type_arguments::NodeWithTypeArguments;
use crate::com::github::javaparser::ast::stmt::for_each_stmt::ForEachStmt;
use crate::com::github::javaparser::ast::r#type::primitive_type::PrimitiveType;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::ast::validator::reserved_keyword_validator::ReservedKeywordValidator;
use crate::com::github::javaparser::ast::validator::single_node_type_validator::SingleNodeTypeValidator;
use crate::com::github::javaparser::ast::validator::tree_visitor_validator::TreeVisitorValidator;
use crate::com::github::javaparser::ast::validator::validator::Validator;
use java::util::Optional;

/// This validator validates according to Java 5 syntax rules.
pub struct Java5Validator {
	base: crate::com::github::javaparser::ast::validator::language_level_validations::java1_4_validator::Java1_4Validator,
	generics_without_diamond_operator: crate::com::github::javaparser::ast::validator::validator::Validator = TreeVisitorValidator::new(|node, reporter| {
	if java::lang::instance_of::<NodeWithTypeArguments>(node) {
		let type_arguments: Optional = (node as NodeWithTypeArguments<? extends Node>).get_type_arguments();
		if type_arguments.isPresent() && type_arguments.get().is_empty() {
			reporter.report(node, UpgradeJavaMessage::new("The diamond operator is not supported.", crate::com::github::javaparser::parser_configuration::LanguageLevel::Java7));
		}
	}
}),
	no_primitive_generic_arguments: crate::com::github::javaparser::ast::validator::validator::Validator = TreeVisitorValidator::new(|node, reporter| {
	if java::lang::instance_of::<NodeWithTypeArguments>(node) {
		let type_arguments: Optional = (node as NodeWithTypeArguments<? extends Node>).get_type_arguments();
		type_arguments.ifPresent(|types| types.forEach(|ty| {
			if java::lang::instance_of::<PrimitiveType>(ty) {
				reporter.report(node, "Type arguments may not be primitive.");
			}
		}));
	}
}),
	for_each_stmt: crate::com::github::javaparser::ast::validator::validator::Validator = SingleNodeTypeValidator::new(java::lang::class_of::<ForEachStmt>(), |node, reporter| {
	let declaration: VariableDeclarationExpr = node.get_variable();
	// assert that the variable declaration expression has exactly one variable declarator
	if declaration.get_variables().size() != 1 {
		reporter.report(node, "A foreach statement's variable declaration must have exactly one variable " + "declarator. Given: " + declaration.get_variables().size() + ".");
	}
}),
	enum_not_allowed: crate::com::github::javaparser::ast::validator::validator::Validator = ReservedKeywordValidator::new("enum"),
}

impl Java5Validator {
	pub fn new() /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::ast::validator::language_level_validations::java5_validator::Java5Validator {
		let mut self_ = Java5Validator {
			base: Java1_4Validator::new(),
			..
		};

		self_.replace(self_.base.base.base.base.base.no_generics, self_.generics_without_diamond_operator);
		self_.add(self_.no_primitive_generic_arguments);
		self_.add(self_.enum_not_allowed);
		self_.add(self_.for_each_stmt);
		// TODO validate annotations on classes, fields and methods but nowhere else
		// The following is probably too simple.
		self_.remove(self_.base.base.base.base.base.no_annotations)?;
		self_.remove(self_.base.base.base.base.base.no_enums)?;
		self_.remove(self_.base.base.base.base.base.no_varargs)?;
		self_.remove(self_.base.base.base.base.base.no_for_each)?;
		self_.remove(self_.base.base.base.base.base.no_static_imports)?;
		self_
	}
}

impl crate::com::github::javaparser::ast::validator::validator::Validator for Java5Validator {}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for Java5Validator {}

impl java::util::function::BiConsumer for Java5Validator {}