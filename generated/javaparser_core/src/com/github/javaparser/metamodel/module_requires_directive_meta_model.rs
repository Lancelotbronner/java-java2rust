use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::modules::module_requires_directive::ModuleRequiresDirective;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ModuleRequiresDirectiveMetaModel {
	base: crate::com::github::javaparser::metamodel::module_directive_meta_model::ModuleDirectiveMetaModel,
	modifiers_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ModuleRequiresDirectiveMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::module_requires_directive_meta_model::ModuleRequiresDirectiveMetaModel {
		let mut self_ = ModuleRequiresDirectiveMetaModel {
			base: ModuleDirectiveMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ModuleRequiresDirective>(), "ModuleRequiresDirective", "com.github.javaparser.ast.modules", false, false),
			modifiers_property_meta_model: null,
			name_property_meta_model: null,
		};
		self_
	}
}