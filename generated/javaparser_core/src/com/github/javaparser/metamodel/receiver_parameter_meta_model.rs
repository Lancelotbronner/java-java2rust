use crate::com::github::javaparser::metamodel::*;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::body::receiver_parameter::ReceiverParameter;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ReceiverParameterMetaModel {
	base: NodeMetaModel,
	annotations_property_meta_model: PropertyMetaModel,
	name_property_meta_model: PropertyMetaModel,
	type_property_meta_model: PropertyMetaModel,
}

impl ReceiverParameterMetaModel {
	fn new(super_base_node_meta_model: &Optional) -> ReceiverParameterMetaModel {
		ReceiverParameterMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ReceiverParameter>(), "ReceiverParameter", "com.github.javaparser.ast.body", false, false),
			annotations_property_meta_model: null,
			name_property_meta_model: null,
			type_property_meta_model: null,
		}
	}
}