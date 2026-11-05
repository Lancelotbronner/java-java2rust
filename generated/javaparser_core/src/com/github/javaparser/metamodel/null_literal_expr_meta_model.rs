use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::null_literal_expr::NullLiteralExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct NullLiteralExprMetaModel {
	base: crate::com::github::javaparser::metamodel::literal_expr_meta_model::LiteralExprMetaModel,
}

impl NullLiteralExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::null_literal_expr_meta_model::NullLiteralExprMetaModel {
		let mut self_ = NullLiteralExprMetaModel {
			base: LiteralExprMetaModel::new(super_base_node_meta_model, java::lang::class_of::<NullLiteralExpr>(), "NullLiteralExpr", "com.github.javaparser.ast.expr", false, false),
		};
		self_
	}
}