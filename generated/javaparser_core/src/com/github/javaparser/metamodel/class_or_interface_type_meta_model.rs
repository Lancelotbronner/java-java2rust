use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ClassOrInterfaceTypeMetaModel {
	base: crate::com::github::javaparser::metamodel::reference_type_meta_model::ReferenceTypeMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	scope_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	type_arguments_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	using_diamond_operator_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ClassOrInterfaceTypeMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::class_or_interface_type_meta_model::ClassOrInterfaceTypeMetaModel {
		let mut self_ = ClassOrInterfaceTypeMetaModel {
			base: ReferenceTypeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ClassOrInterfaceType>(), "ClassOrInterfaceType", "com.github.javaparser.ast.type", false, false),
			name_property_meta_model: null,
			scope_property_meta_model: null,
			type_arguments_property_meta_model: null,
			using_diamond_operator_property_meta_model: null,
		};
		self_
	}
}