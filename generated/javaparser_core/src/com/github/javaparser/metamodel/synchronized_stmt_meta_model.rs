use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::stmt::synchronized_stmt::SynchronizedStmt;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct SynchronizedStmtMetaModel {
	base: crate::com::github::javaparser::metamodel::statement_meta_model::StatementMetaModel,
	body_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	expression_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl SynchronizedStmtMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::synchronized_stmt_meta_model::SynchronizedStmtMetaModel {
		let mut self_ = SynchronizedStmtMetaModel {
			base: StatementMetaModel::new(super_base_node_meta_model, java::lang::class_of::<SynchronizedStmt>(), "SynchronizedStmt", "com.github.javaparser.ast.stmt", false, false),
			body_property_meta_model: null,
			expression_property_meta_model: null,
		};
		self_
	}
}