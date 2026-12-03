use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ClassOrInterfaceDeclarationMetaModel {
	base: crate::com::github::javaparser::metamodel::type_declaration_meta_model::TypeDeclarationMetaModel,
	extended_types_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	implemented_types_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	is_compact_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	is_interface_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	permitted_types_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	type_parameters_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ClassOrInterfaceDeclarationMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::class_or_interface_declaration_meta_model::ClassOrInterfaceDeclarationMetaModel {
		let mut self_ = ClassOrInterfaceDeclarationMetaModel {
			base: TypeDeclarationMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ClassOrInterfaceDeclaration>(), "ClassOrInterfaceDeclaration", "com.github.javaparser.ast.body", false, false),
			extended_types_property_meta_model: null,
			implemented_types_property_meta_model: null,
			is_compact_property_meta_model: null,
			is_interface_property_meta_model: null,
			permitted_types_property_meta_model: null,
			type_parameters_property_meta_model: null,
		};
		self_
	}
}