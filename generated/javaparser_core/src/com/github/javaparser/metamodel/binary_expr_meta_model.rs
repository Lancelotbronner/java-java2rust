use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::binary_expr::BinaryExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct BinaryExprMetaModel {
	base: crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel,
	left_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	operator_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	right_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl BinaryExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::binary_expr_meta_model::BinaryExprMetaModel {
		let mut self_ = BinaryExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<BinaryExpr>(), "BinaryExpr", "com.github.javaparser.ast.expr", false, false),
			left_property_meta_model: null,
			operator_property_meta_model: null,
			right_property_meta_model: null,
		};
		self_
	}
}