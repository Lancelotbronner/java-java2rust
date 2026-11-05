use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ImportDeclarationMetaModel {
	base: crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel,
	is_asterisk_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	is_module_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	is_static_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ImportDeclarationMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::import_declaration_meta_model::ImportDeclarationMetaModel {
		let mut self_ = ImportDeclarationMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ImportDeclaration>(), "ImportDeclaration", "com.github.javaparser.ast", false, false),
			is_asterisk_property_meta_model: null,
			is_module_property_meta_model: null,
			is_static_property_meta_model: null,
			name_property_meta_model: null,
		};
		self_
	}
}