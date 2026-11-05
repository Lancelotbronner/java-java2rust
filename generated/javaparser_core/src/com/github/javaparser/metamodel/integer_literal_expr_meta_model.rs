use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct IntegerLiteralExprMetaModel {
	base: crate::com::github::javaparser::metamodel::literal_string_value_expr_meta_model::LiteralStringValueExprMetaModel,
}

impl IntegerLiteralExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::integer_literal_expr_meta_model::IntegerLiteralExprMetaModel {
		let mut self_ = IntegerLiteralExprMetaModel {
			base: LiteralStringValueExprMetaModel::new(super_base_node_meta_model, java::lang::class_of::<IntegerLiteralExpr>(), "IntegerLiteralExpr", "com.github.javaparser.ast.expr", false, false),
		};
		self_
	}
}