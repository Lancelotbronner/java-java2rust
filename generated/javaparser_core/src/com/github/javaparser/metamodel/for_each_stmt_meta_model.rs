use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::stmt::for_each_stmt::ForEachStmt;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ForEachStmtMetaModel {
	base: crate::com::github::javaparser::metamodel::statement_meta_model::StatementMetaModel,
	body_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	iterable_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	variable_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ForEachStmtMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::for_each_stmt_meta_model::ForEachStmtMetaModel {
		let mut self_ = ForEachStmtMetaModel {
			base: StatementMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ForEachStmt>(), "ForEachStmt", "com.github.javaparser.ast.stmt", false, false),
			body_property_meta_model: null,
			iterable_property_meta_model: null,
			variable_property_meta_model: null,
		};
		self_
	}
}