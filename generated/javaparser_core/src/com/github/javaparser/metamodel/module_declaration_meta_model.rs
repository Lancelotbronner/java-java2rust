use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ModuleDeclarationMetaModel {
	base: crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel,
	annotations_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	directives_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	is_open_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ModuleDeclarationMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::module_declaration_meta_model::ModuleDeclarationMetaModel {
		let mut self_ = ModuleDeclarationMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ModuleDeclaration>(), "ModuleDeclaration", "com.github.javaparser.ast.modules", false, false),
			annotations_property_meta_model: null,
			directives_property_meta_model: null,
			is_open_property_meta_model: null,
			name_property_meta_model: null,
		};
		self_
	}
}