use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct TypeParameterMetaModel {
	base: crate::com::github::javaparser::metamodel::reference_type_meta_model::ReferenceTypeMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	type_bound_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl TypeParameterMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::type_parameter_meta_model::TypeParameterMetaModel {
		let mut self_ = TypeParameterMetaModel {
			base: ReferenceTypeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<TypeParameter>(), "TypeParameter", "com.github.javaparser.ast.type", false, false),
			name_property_meta_model: null,
			type_bound_property_meta_model: null,
		};
		self_
	}
}