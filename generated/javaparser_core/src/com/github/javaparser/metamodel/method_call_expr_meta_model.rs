use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct MethodCallExprMetaModel {
	base: crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel,
	arguments_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	scope_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	type_arguments_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	using_diamond_operator_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl MethodCallExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::method_call_expr_meta_model::MethodCallExprMetaModel {
		let mut self_ = MethodCallExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<MethodCallExpr>(), "MethodCallExpr", "com.github.javaparser.ast.expr", false, false),
			arguments_property_meta_model: null,
			name_property_meta_model: null,
			scope_property_meta_model: null,
			type_arguments_property_meta_model: null,
			using_diamond_operator_property_meta_model: null,
		};
		self_
	}
}