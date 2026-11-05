use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::boolean_literal_expr::BooleanLiteralExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct BooleanLiteralExprMetaModel {
	base: crate::com::github::javaparser::metamodel::literal_expr_meta_model::LiteralExprMetaModel,
	value_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl BooleanLiteralExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::boolean_literal_expr_meta_model::BooleanLiteralExprMetaModel {
		let mut self_ = BooleanLiteralExprMetaModel {
			base: LiteralExprMetaModel::new(super_base_node_meta_model, java::lang::class_of::<BooleanLiteralExpr>(), "BooleanLiteralExpr", "com.github.javaparser.ast.expr", false, false),
			value_property_meta_model: null,
		};
		self_
	}
}