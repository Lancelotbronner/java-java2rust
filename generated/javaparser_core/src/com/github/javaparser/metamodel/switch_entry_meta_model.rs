use crate::com::github::javaparser::ast::Generated;
use crate::com::github::javaparser::ast::stmt::SwitchEntry;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct SwitchEntryMetaModel {
	super_node_meta_model: /* Java */ java::util::Optional /**/,
	declared_property_meta_models: Vec<com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel>,
	derived_property_meta_models: Vec<com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel>,
	constructor_parameters: Vec<com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel>,
	type_: /* Java */ java::lang::Class /**/,
	name: String,
	package_name: String,
	is_abstract: bool,
	has_wildcard: bool,
	comment_property_meta_model: com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	guard_property_meta_model: com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	is_default_property_meta_model: com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	labels_property_meta_model: com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	statements_property_meta_model: com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	type_property_meta_model: com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	switch_statement_entry_property_meta_model: com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl SwitchEntryMetaModel {
	fn new(super_base_node_meta_model: &/* Java */ java::util::Optional /**/) -> com::github::javaparser::metamodel::switch_entry_meta_model::SwitchEntryMetaModel {
		super(super_base_node_meta_model, SwitchEntry.class, "SwitchEntry", "com.github.javaparser.ast.stmt", false, false);
	}
}