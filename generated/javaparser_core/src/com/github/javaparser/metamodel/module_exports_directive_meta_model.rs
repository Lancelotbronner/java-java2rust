use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::modules::module_exports_directive::ModuleExportsDirective;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ModuleExportsDirectiveMetaModel {
	base: crate::com::github::javaparser::metamodel::module_directive_meta_model::ModuleDirectiveMetaModel,
	module_names_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ModuleExportsDirectiveMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::module_exports_directive_meta_model::ModuleExportsDirectiveMetaModel {
		let mut self_ = ModuleExportsDirectiveMetaModel {
			base: ModuleDirectiveMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ModuleExportsDirective>(), "ModuleExportsDirective", "com.github.javaparser.ast.modules", false, false),
			module_names_property_meta_model: null,
			name_property_meta_model: null,
		};
		self_
	}
}