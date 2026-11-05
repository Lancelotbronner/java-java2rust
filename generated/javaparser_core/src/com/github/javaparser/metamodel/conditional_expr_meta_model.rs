use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::conditional_expr::ConditionalExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ConditionalExprMetaModel {
	base: crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel,
	condition_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	else_expr_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	then_expr_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ConditionalExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::conditional_expr_meta_model::ConditionalExprMetaModel {
		let mut self_ = ConditionalExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ConditionalExpr>(), "ConditionalExpr", "com.github.javaparser.ast.expr", false, false),
			condition_property_meta_model: null,
			else_expr_property_meta_model: null,
			then_expr_property_meta_model: null,
		};
		self_
	}
}