use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::stmt::labeled_stmt::LabeledStmt;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct LabeledStmtMetaModel {
	base: crate::com::github::javaparser::metamodel::statement_meta_model::StatementMetaModel,
	label_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	statement_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl LabeledStmtMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::labeled_stmt_meta_model::LabeledStmtMetaModel {
		let mut self_ = LabeledStmtMetaModel {
			base: StatementMetaModel::new(super_base_node_meta_model, java::lang::class_of::<LabeledStmt>(), "LabeledStmt", "com.github.javaparser.ast.stmt", false, false),
			label_property_meta_model: null,
			statement_property_meta_model: null,
		};
		self_
	}
}