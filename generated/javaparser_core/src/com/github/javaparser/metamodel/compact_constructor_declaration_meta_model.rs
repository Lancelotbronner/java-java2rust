use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::body::compact_constructor_declaration::CompactConstructorDeclaration;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct CompactConstructorDeclarationMetaModel {
	base: crate::com::github::javaparser::metamodel::body_declaration_meta_model::BodyDeclarationMetaModel,
	body_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	modifiers_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	thrown_exceptions_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	type_parameters_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl CompactConstructorDeclarationMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::compact_constructor_declaration_meta_model::CompactConstructorDeclarationMetaModel {
		let mut self_ = CompactConstructorDeclarationMetaModel {
			base: BodyDeclarationMetaModel::new(super_base_node_meta_model, java::lang::class_of::<CompactConstructorDeclaration>(), "CompactConstructorDeclaration", "com.github.javaparser.ast.body", false, false),
			body_property_meta_model: null,
			modifiers_property_meta_model: null,
			name_property_meta_model: null,
			thrown_exceptions_property_meta_model: null,
			type_parameters_property_meta_model: null,
		};
		self_
	}
}