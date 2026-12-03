use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::stmt::catch_clause::CatchClause;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct CatchClauseMetaModel {
	base: crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel,
	body_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	parameter_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl CatchClauseMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::catch_clause_meta_model::CatchClauseMetaModel {
		let mut self_ = CatchClauseMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<CatchClause>(), "CatchClause", "com.github.javaparser.ast.stmt", false, false),
			body_property_meta_model: null,
			parameter_property_meta_model: null,
		};
		self_
	}
}