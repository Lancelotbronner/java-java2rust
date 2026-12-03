use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct LambdaExprMetaModel {
	base: crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel,
	body_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	is_enclosing_parameters_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	parameters_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	expression_body_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl LambdaExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::lambda_expr_meta_model::LambdaExprMetaModel {
		let mut self_ = LambdaExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<LambdaExpr>(), "LambdaExpr", "com.github.javaparser.ast.expr", false, false),
			body_property_meta_model: null,
			is_enclosing_parameters_property_meta_model: null,
			parameters_property_meta_model: null,
			expression_body_property_meta_model: null,
		};
		self_
	}
}