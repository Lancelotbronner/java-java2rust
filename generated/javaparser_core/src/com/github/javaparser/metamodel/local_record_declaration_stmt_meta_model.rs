use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::stmt::local_record_declaration_stmt::LocalRecordDeclarationStmt;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct LocalRecordDeclarationStmtMetaModel {
	base: crate::com::github::javaparser::metamodel::statement_meta_model::StatementMetaModel,
	record_declaration_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl LocalRecordDeclarationStmtMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::local_record_declaration_stmt_meta_model::LocalRecordDeclarationStmtMetaModel {
		let mut self_ = LocalRecordDeclarationStmtMetaModel {
			base: StatementMetaModel::new(super_base_node_meta_model, java::lang::class_of::<LocalRecordDeclarationStmt>(), "LocalRecordDeclarationStmt", "com.github.javaparser.ast.stmt", false, false),
			record_declaration_property_meta_model: null,
		};
		self_
	}
}