use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::r#type::void_type::VoidType;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct VoidTypeMetaModel {
	base: crate::com::github::javaparser::metamodel::type_meta_model::TypeMetaModel,
}

impl VoidTypeMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::void_type_meta_model::VoidTypeMetaModel {
		let mut self_ = VoidTypeMetaModel {
			base: TypeMetaModel::new(super_base_node_meta_model, java::lang::class_of::<VoidType>(), "VoidType", "com.github.javaparser.ast.type", false, false),
		};
		self_
	}
}