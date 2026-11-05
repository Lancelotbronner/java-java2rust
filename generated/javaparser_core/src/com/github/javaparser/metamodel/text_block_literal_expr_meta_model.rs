use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::text_block_literal_expr::TextBlockLiteralExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct TextBlockLiteralExprMetaModel {
	base: crate::com::github::javaparser::metamodel::literal_string_value_expr_meta_model::LiteralStringValueExprMetaModel,
}

impl TextBlockLiteralExprMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::text_block_literal_expr_meta_model::TextBlockLiteralExprMetaModel {
		let mut self_ = TextBlockLiteralExprMetaModel {
			base: LiteralStringValueExprMetaModel::new(super_base_node_meta_model, java::lang::class_of::<TextBlockLiteralExpr>(), "TextBlockLiteralExpr", "com.github.javaparser.ast.expr", false, false),
		};
		self_
	}
}