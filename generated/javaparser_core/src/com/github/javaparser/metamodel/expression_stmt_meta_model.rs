use crate::com::github::javaparser::metamodel::*;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ExpressionStmtMetaModel {
	base: StatementMetaModel,
	expression_property_meta_model: PropertyMetaModel,
}

impl ExpressionStmtMetaModel {
	fn new(super_base_node_meta_model: &Optional) -> ExpressionStmtMetaModel {
		ExpressionStmtMetaModel {
			base: StatementMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ExpressionStmt>(), "ExpressionStmt", "com.github.javaparser.ast.stmt", false, false),
			expression_property_meta_model: null,
		}
	}
}