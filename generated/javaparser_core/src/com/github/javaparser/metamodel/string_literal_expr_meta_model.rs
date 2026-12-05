use crate::com::github::javaparser::metamodel::*;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::string_literal_expr::StringLiteralExpr;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct StringLiteralExprMetaModel {
	base: LiteralStringValueExprMetaModel,
}

impl StringLiteralExprMetaModel {
	fn new(super_base_node_meta_model: &Optional) -> StringLiteralExprMetaModel {
		StringLiteralExprMetaModel {
			base: LiteralStringValueExprMetaModel::new(super_base_node_meta_model, java::lang::class_of::<StringLiteralExpr>(), "StringLiteralExpr", "com.github.javaparser.ast.expr", false, false),
		}
	}
}