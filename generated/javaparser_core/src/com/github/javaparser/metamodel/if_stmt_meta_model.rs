use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::stmt::if_stmt::IfStmt;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct IfStmtMetaModel {
	base: crate::com::github::javaparser::metamodel::statement_meta_model::StatementMetaModel,
	condition_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	else_stmt_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	then_stmt_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	cascading_if_stmt_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	else_block_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	else_branch_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	then_block_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl IfStmtMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::if_stmt_meta_model::IfStmtMetaModel {
		let mut self_ = IfStmtMetaModel {
			base: StatementMetaModel::new(super_base_node_meta_model, java::lang::class_of::<IfStmt>(), "IfStmt", "com.github.javaparser.ast.stmt", false, false),
			condition_property_meta_model: null,
			else_stmt_property_meta_model: null,
			then_stmt_property_meta_model: null,
			cascading_if_stmt_property_meta_model: null,
			else_block_property_meta_model: null,
			else_branch_property_meta_model: null,
			then_block_property_meta_model: null,
		};
		self_
	}
}