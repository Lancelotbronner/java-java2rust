use crate::com::github::javaparser::metamodel::*;
use java::lang::*;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::modules::module_directive::ModuleDirective;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ModuleDirectiveMetaModel {
	base: NodeMetaModel,
}

impl ModuleDirectiveMetaModel {
	fn new(super_base_node_meta_model: &Optional) -> ModuleDirectiveMetaModel {
		ModuleDirectiveMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ModuleDirective>(), "ModuleDirective", "com.github.javaparser.ast.modules", true, false),
		}
	}

	fn new(super_node_meta_model: &Optional, r#type: &Class, name: &String, package_name: &String, is_abstract: bool, has_wildcard: bool) -> ModuleDirectiveMetaModel {
		ModuleDirectiveMetaModel {
			base: NodeMetaModel::new(super_node_meta_model, r#type, name, package_name, is_abstract, has_wildcard),
		}
	}
}