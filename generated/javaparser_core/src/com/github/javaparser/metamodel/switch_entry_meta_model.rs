use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct SwitchEntryMetaModel {
	base: crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel,
	guard_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	is_default_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	labels_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	statements_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	type_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	switch_statement_entry_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl SwitchEntryMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::switch_entry_meta_model::SwitchEntryMetaModel {
		let mut self_ = SwitchEntryMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<SwitchEntry>(), "SwitchEntry", "com.github.javaparser.ast.stmt", false, false),
			guard_property_meta_model: null,
			is_default_property_meta_model: null,
			labels_property_meta_model: null,
			statements_property_meta_model: null,
			type_property_meta_model: null,
			switch_statement_entry_property_meta_model: null,
		};
		self_
	}
}