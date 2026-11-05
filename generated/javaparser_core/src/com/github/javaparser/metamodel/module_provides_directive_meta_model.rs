use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::modules::module_provides_directive::ModuleProvidesDirective;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ModuleProvidesDirectiveMetaModel {
	base: crate::com::github::javaparser::metamodel::module_directive_meta_model::ModuleDirectiveMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	with_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ModuleProvidesDirectiveMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::module_provides_directive_meta_model::ModuleProvidesDirectiveMetaModel {
		let mut self_ = ModuleProvidesDirectiveMetaModel {
			base: ModuleDirectiveMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ModuleProvidesDirective>(), "ModuleProvidesDirective", "com.github.javaparser.ast.modules", false, false),
			name_property_meta_model: null,
			with_property_meta_model: null,
		};
		self_
	}
}