use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct VariableDeclarationExprMetaModel {
	base: crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel,
	annotations_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	modifiers_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	variables_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	maximum_common_type_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl VariableDeclarationExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::variable_declaration_expr_meta_model::VariableDeclarationExprMetaModel {
		let mut self_ = VariableDeclarationExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<VariableDeclarationExpr>(), "VariableDeclarationExpr", "com.github.javaparser.ast.expr", false, false),
			annotations_property_meta_model: null,
			modifiers_property_meta_model: null,
			variables_property_meta_model: null,
			maximum_common_type_property_meta_model: null,
		};
		self_
	}
}