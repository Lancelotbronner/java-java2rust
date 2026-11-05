use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct WildcardTypeMetaModel {
	base: crate::com::github::javaparser::metamodel::type_meta_model::TypeMetaModel,
	extended_type_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	super_type_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl WildcardTypeMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::wildcard_type_meta_model::WildcardTypeMetaModel {
		let mut self_ = WildcardTypeMetaModel {
			base: TypeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<WildcardType>(), "WildcardType", "com.github.javaparser.ast.type", false, false),
			extended_type_property_meta_model: null,
			super_type_property_meta_model: null,
		};
		self_
	}
}