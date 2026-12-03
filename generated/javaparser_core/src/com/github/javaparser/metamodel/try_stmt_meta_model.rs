use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::stmt::try_stmt::TryStmt;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct TryStmtMetaModel {
	base: crate::com::github::javaparser::metamodel::statement_meta_model::StatementMetaModel,
	catch_clauses_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	finally_block_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	resources_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	try_block_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl TryStmtMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::try_stmt_meta_model::TryStmtMetaModel {
		let mut self_ = TryStmtMetaModel {
			base: StatementMetaModel::new(super_base_node_meta_model, java::lang::class_of::<TryStmt>(), "TryStmt", "com.github.javaparser.ast.stmt", false, false),
			catch_clauses_property_meta_model: null,
			finally_block_property_meta_model: null,
			resources_property_meta_model: null,
			try_block_property_meta_model: null,
		};
		self_
	}
}