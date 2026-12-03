use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::body::enum_constant_declaration::EnumConstantDeclaration;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct EnumConstantDeclarationMetaModel {
	base: crate::com::github::javaparser::metamodel::body_declaration_meta_model::BodyDeclarationMetaModel,
	arguments_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	class_body_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
	name_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl EnumConstantDeclarationMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::enum_constant_declaration_meta_model::EnumConstantDeclarationMetaModel {
		let mut self_ = EnumConstantDeclarationMetaModel {
			base: BodyDeclarationMetaModel::new(super_base_node_meta_model, java::lang::class_of::<EnumConstantDeclaration>(), "EnumConstantDeclaration", "com.github.javaparser.ast.body", false, false),
			arguments_property_meta_model: null,
			class_body_property_meta_model: null,
			name_property_meta_model: null,
		};
		self_
	}
}