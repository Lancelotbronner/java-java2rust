use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration;
use java::util::Optional;

/// This file, class, and its contents are completely generated based on:
/// <ul>
/// <li>The contents and annotations within the package `com.github.javaparser.ast`, and</li>
/// <li>`ALL_NODE_CLASSES` within the class `com.github.javaparser.generator.metamodel.MetaModelGenerator`.</li>
/// </ul>
/// For this reason, any changes made directly to this file will be overwritten the next time generators are run.
pub struct ConstructorDeclarationMetaModel {
	base: crate::com::github::javaparser::metamodel::callable_declaration_meta_model::CallableDeclarationMetaModel,
	body_property_meta_model: crate::com::github::javaparser::metamodel::property_meta_model::PropertyMetaModel,
}

impl ConstructorDeclarationMetaModel {
	fn new(super_base_node_meta_model: &java::util::Optional) -> crate::com::github::javaparser::metamodel::constructor_declaration_meta_model::ConstructorDeclarationMetaModel {
		let mut self_ = ConstructorDeclarationMetaModel {
			base: CallableDeclarationMetaModel::new(super_base_node_meta_model, java::lang::class_of::<ConstructorDeclaration>(), "ConstructorDeclaration", "com.github.javaparser.ast.body", false, false),
			body_property_meta_model: null,
		};
		self_
	}
}