use crate::com::github::javaparser::metamodel::*;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::r#type::array_type::ArrayType;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ArrayTypeMetaModel {
	base: ReferenceTypeMetaModel,
	component_type_property_meta_model: PropertyMetaModel,
	origin_property_meta_model: PropertyMetaModel,
}

impl ArrayTypeMetaModel {
	fn new(super_base_node_meta_model: &Optional) -> ArrayTypeMetaModel {
		ArrayTypeMetaModel {
			base: ReferenceTypeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ArrayType>(), "ArrayType", "com.github.javaparser.ast.type", false, false),
			component_type_property_meta_model: null,
			origin_property_meta_model: null,
		}
	}
}