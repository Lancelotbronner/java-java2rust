use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::expr::name::Name;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct NameMetaModel {
	base: crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel,
	identifier_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	qualifier_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl NameMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::name_meta_model::NameMetaModel {
		let mut self_ = NameMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<Name>(), "Name", "com.github.javaparser.ast.expr", false, false),
			identifier_property_meta_model: null,
			qualifier_property_meta_model: null,
		};
		self_
	}
}