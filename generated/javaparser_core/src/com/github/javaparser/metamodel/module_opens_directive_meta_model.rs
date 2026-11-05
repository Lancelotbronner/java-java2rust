use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::modules::module_opens_directive::ModuleOpensDirective;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ModuleOpensDirectiveMetaModel {
	base: crate::com::github::javaparser::metamodel::module_directive_meta_model::ModuleDirectiveMetaModel,
	module_names_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ModuleOpensDirectiveMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::module_opens_directive_meta_model::ModuleOpensDirectiveMetaModel {
		let mut self_ = ModuleOpensDirectiveMetaModel {
			base: ModuleDirectiveMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ModuleOpensDirective>(), "ModuleOpensDirective", "com.github.javaparser.ast.modules", false, false),
			module_names_property_meta_model: null,
			name_property_meta_model: null,
		};
		self_
	}
}