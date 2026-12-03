use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct AnnotationMemberDeclarationMetaModel {
	base: crate::com::github::javaparser::metamodel::body_declaration_meta_model::BodyDeclarationMetaModel,
	default_value_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	modifiers_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	type_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl AnnotationMemberDeclarationMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::annotation_member_declaration_meta_model::AnnotationMemberDeclarationMetaModel {
		let mut self_ = AnnotationMemberDeclarationMetaModel {
			base: BodyDeclarationMetaModel::new(super_base_node_meta_model, java::lang::class_of::<AnnotationMemberDeclaration>(), "AnnotationMemberDeclaration", "com.github.javaparser.ast.body", false, false),
			default_value_property_meta_model: null,
			modifiers_property_meta_model: null,
			name_property_meta_model: null,
			type_property_meta_model: null,
		};
		self_
	}
}