use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::stmt::statement::Statement;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct StatementMetaModel {
	base: crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel,
}

impl StatementMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::statement_meta_model::StatementMetaModel {
		let mut self_ = StatementMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<Statement>(), "Statement", "com.github.javaparser.ast.stmt", true, false),
		};
		self_
	}

	fn new(super_node_meta_model: &java::util::Optional, r#type: &java::lang::Class, name: &java::lang::String, package_name: &java::lang::String, is_abstract: bool, has_wildcard: bool) -> crate::com::github::javaparser::metamodel::statement_meta_model::StatementMetaModel {
		let mut self_ = StatementMetaModel {
			base: NodeMetaModel::new(super_node_meta_model, r#type, name, package_name, is_abstract, has_wildcard),
		};
		self_
	}
}