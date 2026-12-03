use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::unary_expr::UnaryExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct UnaryExprMetaModel {
	base: crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel,
	expression_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	operator_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	postfix_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	prefix_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl UnaryExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::unary_expr_meta_model::UnaryExprMetaModel {
		let mut self_ = UnaryExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<UnaryExpr>(), "UnaryExpr", "com.github.javaparser.ast.expr", false, false),
			expression_property_meta_model: null,
			operator_property_meta_model: null,
			postfix_property_meta_model: null,
			prefix_property_meta_model: null,
		};
		self_
	}
}