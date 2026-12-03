use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::assign_expr::AssignExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct AssignExprMetaModel {
	base: crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel,
	operator_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	target_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	value_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl AssignExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::assign_expr_meta_model::AssignExprMetaModel {
		let mut self_ = AssignExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<AssignExpr>(), "AssignExpr", "com.github.javaparser.ast.expr", false, false),
			operator_property_meta_model: null,
			target_property_meta_model: null,
			value_property_meta_model: null,
		};
		self_
	}
}