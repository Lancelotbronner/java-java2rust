use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::package_declaration::PackageDeclaration;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct PackageDeclarationMetaModel {
	base: crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel,
	annotations_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl PackageDeclarationMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::package_declaration_meta_model::PackageDeclarationMetaModel {
		let mut self_ = PackageDeclarationMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<PackageDeclaration>(), "PackageDeclaration", "com.github.javaparser.ast", false, false),
			annotations_property_meta_model: null,
			name_property_meta_model: null,
		};
		self_
	}
}