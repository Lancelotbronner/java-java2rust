use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct FieldDeclarationMetaModel {
	base: crate::com::github::javaparser::metamodel::body_declaration_meta_model::BodyDeclarationMetaModel,
	modifiers_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	variables_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	maximum_common_type_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl FieldDeclarationMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::field_declaration_meta_model::FieldDeclarationMetaModel {
		let mut self_ = FieldDeclarationMetaModel {
			base: BodyDeclarationMetaModel::new(super_base_node_meta_model, java::lang::class_of::<FieldDeclaration>(), "FieldDeclaration", "com.github.javaparser.ast.body", false, false),
			modifiers_property_meta_model: null,
			variables_property_meta_model: null,
			maximum_common_type_property_meta_model: null,
		};
		self_
	}
}