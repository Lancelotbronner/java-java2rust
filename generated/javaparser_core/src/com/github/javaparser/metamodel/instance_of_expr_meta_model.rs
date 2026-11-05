use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::instance_of_expr::InstanceOfExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct InstanceOfExprMetaModel {
	base: crate::com::github::javaparser::metamodel::expression_meta_model::ExpressionMetaModel,
	expression_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	pattern_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	type_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl InstanceOfExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::instance_of_expr_meta_model::InstanceOfExprMetaModel {
		let mut self_ = InstanceOfExprMetaModel {
			base: ExpressionMetaModel::new(super_base_node_meta_model, java::lang::class_of::<InstanceOfExpr>(), "InstanceOfExpr", "com.github.javaparser.ast.expr", false, false),
			expression_property_meta_model: null,
			pattern_property_meta_model: null,
			type_property_meta_model: null,
		};
		self_
	}
}