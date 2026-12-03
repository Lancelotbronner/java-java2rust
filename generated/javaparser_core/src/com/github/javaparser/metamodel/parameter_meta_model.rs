use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::body::parameter::Parameter;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ParameterMetaModel {
	base: crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel,
	annotations_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	is_var_args_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	modifiers_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	type_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	var_args_annotations_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ParameterMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::parameter_meta_model::ParameterMetaModel {
		let mut self_ = ParameterMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<Parameter>(), "Parameter", "com.github.javaparser.ast.body", false, false),
			annotations_property_meta_model: null,
			is_var_args_property_meta_model: null,
			modifiers_property_meta_model: null,
			name_property_meta_model: null,
			type_property_meta_model: null,
			var_args_annotations_property_meta_model: null,
		};
		self_
	}
}