use crate::com::github::javaparser::ast::array_creation_level::ArrayCreationLevel;
use crate::com::github::javaparser::ast::generated::Generated;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ArrayCreationLevelMetaModel {
	base: crate::com::github::javaparser::metamodel::node_meta_model::NodeMetaModel,
	annotations_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	dimension_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ArrayCreationLevelMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::array_creation_level_meta_model::ArrayCreationLevelMetaModel {
		let mut self_ = ArrayCreationLevelMetaModel {
			base: NodeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ArrayCreationLevel>(), "ArrayCreationLevel", "com.github.javaparser.ast", false, false),
			annotations_property_meta_model: null,
			dimension_property_meta_model: null,
		};
		self_
	}
}