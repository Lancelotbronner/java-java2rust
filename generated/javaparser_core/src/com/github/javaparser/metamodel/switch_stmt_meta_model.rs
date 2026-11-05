use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct SwitchStmtMetaModel {
	base: crate::com::github::javaparser::metamodel::statement_meta_model::StatementMetaModel,
	entries_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	selector_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl SwitchStmtMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::switch_stmt_meta_model::SwitchStmtMetaModel {
		let mut self_ = SwitchStmtMetaModel {
			base: StatementMetaModel::new(super_base_node_meta_model, java::lang::class_of::<SwitchStmt>(), "SwitchStmt", "com.github.javaparser.ast.stmt", false, false),
			entries_property_meta_model: null,
			selector_property_meta_model: null,
		};
		self_
	}
}